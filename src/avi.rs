//! Minimal AVI muxer: MJPEG video + optional 16-bit stereo PCM. Pure Rust, no ffmpeg.
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};

pub struct Avi {
    f: BufWriter<File>,
    frames: u32,
    audio_samples: u32, // stereo frames written
    index: Vec<([u8; 4], u32, u32)>,
    movi_start: u64, // position of the 'movi' fourcc
    pos_riff: u64,
    pos_movi_size: u64,
    pos_avih_frames: u64,
    pos_vstrh_len: u64,
    pos_astrh_len: Option<u64>,
}

fn le(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

impl Avi {
    pub fn create(path: &str, w: u32, h: u32, fps: u32, audio_rate: Option<u32>) -> Result<Avi, String> {
        let f = File::create(path).map_err(|e| format!("{path}: {e}"))?;
        let mut a = Avi { f: BufWriter::new(f), frames: 0, audio_samples: 0, index: vec![], movi_start: 0, pos_riff: 0, pos_movi_size: 0, pos_avih_frames: 0, pos_vstrh_len: 0, pos_astrh_len: None };
        a.header(w, h, fps, audio_rate).map_err(|e| e.to_string())?;
        Ok(a)
    }

    fn header(&mut self, w: u32, h: u32, fps: u32, audio_rate: Option<u32>) -> std::io::Result<()> {
        let streams = if audio_rate.is_some() { 2 } else { 1 };
        let f = &mut self.f;
        f.write_all(b"RIFF")?;
        self.pos_riff = f.stream_position()?;
        f.write_all(&le(0))?;
        f.write_all(b"AVI LIST")?;
        let hdrl_size_pos = f.stream_position()?;
        f.write_all(&le(0))?;
        f.write_all(b"hdrl")?;
        // main header
        f.write_all(b"avih")?;
        f.write_all(&le(56))?;
        f.write_all(&le(1_000_000 / fps.max(1)))?; // microseconds per frame
        f.write_all(&le(0))?; // max bytes per second
        f.write_all(&le(0))?; // padding granularity
        f.write_all(&le(0x10))?; // has index
        self.pos_avih_frames = f.stream_position()?;
        f.write_all(&le(0))?; // total frames (patched)
        f.write_all(&le(0))?; // initial frames
        f.write_all(&le(streams))?;
        f.write_all(&le(w * h * 3))?;
        f.write_all(&le(w))?;
        f.write_all(&le(h))?;
        f.write_all(&[0u8; 16])?;
        // video stream
        f.write_all(b"LIST")?;
        f.write_all(&le(4 + 8 + 56 + 8 + 40))?;
        f.write_all(b"strl")?;
        f.write_all(b"strh")?;
        f.write_all(&le(56))?;
        f.write_all(b"vidsMJPG")?;
        f.write_all(&le(0))?; // flags
        f.write_all(&[0u8; 4])?; // priority + language
        f.write_all(&le(0))?; // initial frames
        f.write_all(&le(1))?; // scale
        f.write_all(&le(fps))?; // rate
        f.write_all(&le(0))?; // start
        self.pos_vstrh_len = f.stream_position()?;
        f.write_all(&le(0))?; // length (patched)
        f.write_all(&le(w * h * 3))?;
        f.write_all(&le(u32::MAX))?; // quality
        f.write_all(&le(0))?; // sample size
        for v in [0u16, 0, w as u16, h as u16] {
            f.write_all(&v.to_le_bytes())?;
        }
        f.write_all(b"strf")?;
        f.write_all(&le(40))?;
        f.write_all(&le(40))?;
        f.write_all(&le(w))?;
        f.write_all(&le(h))?;
        f.write_all(&1u16.to_le_bytes())?;
        f.write_all(&24u16.to_le_bytes())?;
        f.write_all(b"MJPG")?;
        f.write_all(&le(w * h * 3))?;
        f.write_all(&[0u8; 16])?;
        if let Some(rate) = audio_rate {
            f.write_all(b"LIST")?;
            f.write_all(&le(4 + 8 + 56 + 8 + 18))?;
            f.write_all(b"strl")?;
            f.write_all(b"strh")?;
            f.write_all(&le(56))?;
            f.write_all(b"auds")?;
            f.write_all(&le(0))?; // handler
            f.write_all(&le(0))?; // flags
            f.write_all(&[0u8; 4])?;
            f.write_all(&le(0))?;
            f.write_all(&le(1))?; // scale
            f.write_all(&le(rate))?; // rate
            f.write_all(&le(0))?;
            self.pos_astrh_len = Some(f.stream_position()?);
            f.write_all(&le(0))?; // length in samples (patched)
            f.write_all(&le(rate * 4))?;
            f.write_all(&le(u32::MAX))?;
            f.write_all(&le(4))?; // sample size
            f.write_all(&[0u8; 8])?;
            f.write_all(b"strf")?;
            f.write_all(&le(18))?;
            f.write_all(&1u16.to_le_bytes())?; // PCM
            f.write_all(&2u16.to_le_bytes())?; // channels
            f.write_all(&le(rate))?;
            f.write_all(&le(rate * 4))?;
            f.write_all(&4u16.to_le_bytes())?;
            f.write_all(&16u16.to_le_bytes())?;
            f.write_all(&0u16.to_le_bytes())?;
        }
        let end = f.stream_position()?;
        f.seek(SeekFrom::Start(hdrl_size_pos))?;
        f.write_all(&le((end - hdrl_size_pos - 4) as u32))?;
        f.seek(SeekFrom::Start(end))?;
        f.write_all(b"LIST")?;
        self.pos_movi_size = f.stream_position()?;
        f.write_all(&le(0))?;
        self.movi_start = f.stream_position()?;
        f.write_all(b"movi")?;
        Ok(())
    }

    fn chunk(&mut self, id: [u8; 4], data: &[u8]) -> Result<(), String> {
        let off = (self.f.stream_position().map_err(|e| e.to_string())? - self.movi_start) as u32;
        let f = &mut self.f;
        (|| -> std::io::Result<()> {
            f.write_all(&id)?;
            f.write_all(&le(data.len() as u32))?;
            f.write_all(data)?;
            if data.len() % 2 == 1 {
                f.write_all(&[0])?;
            }
            Ok(())
        })()
        .map_err(|e| e.to_string())?;
        self.index.push((id, off, data.len() as u32));
        Ok(())
    }

    pub fn video(&mut self, jpeg: &[u8]) -> Result<(), String> {
        self.frames += 1;
        self.chunk(*b"00dc", jpeg)
    }

    /// Interleaved stereo i16 samples.
    pub fn audio(&mut self, samples: &[i16]) -> Result<(), String> {
        self.audio_samples += (samples.len() / 2) as u32;
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.chunk(*b"01wb", &bytes)
    }

    pub fn finish(mut self) -> Result<(), String> {
        (|| -> std::io::Result<()> {
            let movi_end = self.f.stream_position()?;
            self.f.write_all(b"idx1")?;
            self.f.write_all(&le(self.index.len() as u32 * 16))?;
            for (id, off, size) in std::mem::take(&mut self.index) {
                self.f.write_all(&id)?;
                self.f.write_all(&le(0x10))?;
                self.f.write_all(&le(off))?;
                self.f.write_all(&le(size))?;
            }
            let end = self.f.stream_position()?;
            let mut patch = |at: u64, v: u32| -> std::io::Result<()> {
                self.f.seek(SeekFrom::Start(at))?;
                self.f.write_all(&le(v))
            };
            patch(self.pos_riff, (end - 8) as u32)?;
            patch(self.pos_movi_size, (movi_end - self.movi_start) as u32)?;
            patch(self.pos_avih_frames, self.frames)?;
            patch(self.pos_vstrh_len, self.frames)?;
            if let Some(p) = self.pos_astrh_len {
                patch(p, self.audio_samples)?;
            }
            self.f.flush()
        })()
        .map_err(|e| e.to_string())
    }
}
