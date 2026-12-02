//! Mix the project's WAV tracks into one 44.1 kHz stereo 16-bit WAV.
use crate::scene::Project;

const RATE: u32 = 44100;

/// Returns None when the project has no audio tracks.
pub fn mix(p: &Project, out: &str) -> Result<Option<()>, String> {
    if p.audio.is_empty() {
        return Ok(None);
    }
    let n = (p.duration() * RATE as f32) as usize;
    let mut buf = vec![0f32; n * 2];
    for a in &p.audio {
        let mut r = hound::WavReader::open(&a.file).map_err(|e| format!("{}: {e}", a.file))?;
        let spec = r.spec();
        let ch = spec.channels.max(1) as usize;
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => r.samples::<f32>().collect::<Result<_, _>>(),
            hound::SampleFormat::Int => {
                let max = (1i64 << (spec.bits_per_sample - 1)) as f32;
                r.samples::<i32>().map(|s| s.map(|v| v as f32 / max)).collect()
            }
        }
        .map_err(|e| format!("{}: {e}", a.file))?;
        let frames = samples.len() / ch;
        let start = (a.start.max(0.0) * RATE as f32) as usize;
        let len = (frames as u64 * RATE as u64 / spec.sample_rate.max(1) as u64) as usize; // nearest-sample resample
        for i in 0..len {
            let o = start + i;
            if o >= n {
                break;
            }
            let src = (i as u64 * spec.sample_rate as u64 / RATE as u64) as usize;
            let (l, rt) = (samples[src * ch], samples[src * ch + (ch > 1) as usize]);
            buf[o * 2] += l * a.volume;
            buf[o * 2 + 1] += rt * a.volume;
        }
    }
    let spec = hound::WavSpec { channels: 2, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(out, spec).map_err(|e| format!("{out}: {e}"))?;
    for s in buf {
        w.write_sample((s.clamp(-1.0, 1.0) * 32767.0) as i16).map_err(|e| e.to_string())?;
    }
    w.finalize().map_err(|e| e.to_string())?;
    Ok(Some(()))
}
