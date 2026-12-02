//! Built-in live microphone recorder to 16-bit PCM WAV via cpal.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct MicRecorder {
    _stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    sample_rate: u32,
    channels: u16,
    pub insert_at: f32,
}

impl MicRecorder {
    pub fn start(insert_at: f32) -> Result<Self, String> {
        let host = cpal::default_host();
        let dev = host
            .default_input_device()
            .ok_or_else(|| "No microphone input device found".to_string())?;
        let cfg = dev
            .default_input_config()
            .map_err(|e| format!("mic config failed: {e}"))?;
        let sample_rate = cfg.sample_rate();
        let channels = cfg.channels();
        let fmt = cfg.sample_format();
        let stream_cfg: cpal::StreamConfig = cfg.into();
        let samples = Arc::new(Mutex::new(Vec::<f32>::new()));
        let sink = Arc::clone(&samples);

        let err_fn = |err| eprintln!("mic stream error: {err}");
        let stream = match fmt {
            cpal::SampleFormat::F32 => dev.build_input_stream(
                stream_cfg.clone(),
                move |data: &[f32], _| {
                    if let Ok(mut buf) = sink.lock() {
                        buf.extend_from_slice(data);
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::I16 => dev.build_input_stream(
                stream_cfg.clone(),
                move |data: &[i16], _| {
                    if let Ok(mut buf) = sink.lock() {
                        buf.extend(data.iter().map(|&v| v as f32 / 32768.0));
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::U16 => dev.build_input_stream(
                stream_cfg,
                move |data: &[u16], _| {
                    if let Ok(mut buf) = sink.lock() {
                        buf.extend(data.iter().map(|&v| (v as f32 - 32768.0) / 32768.0));
                    }
                },
                err_fn,
                None,
            ),
            other => return Err(format!("Unsupported mic sample format: {other:?}")),
        }
        .map_err(|e| format!("failed to open mic stream: {e}"))?;

        stream.play().map_err(|e| format!("failed to start recording: {e}"))?;
        Ok(Self {
            _stream: stream,
            samples,
            sample_rate,
            channels,
            insert_at,
        })
    }

    pub fn level(&self) -> f32 {
        if let Ok(buf) = self.samples.lock() {
            let tail = buf.len().saturating_sub(2048);
            let slice = &buf[tail..];
            if slice.is_empty() {
                return 0.0;
            }
            let rms = (slice.iter().map(|x| x * x).sum::<f32>() / slice.len() as f32).sqrt();
            (rms * 3.5).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn stop_and_save(self) -> Result<(PathBuf, f32), String> {
        drop(self._stream);
        let dir = directr::tts::base_dir().join("recordings");
        std::fs::create_dir_all(&dir).map_err(|e| format!("create recordings dir: {e}"))?;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let path = dir.join(format!("mic_{ts}.wav"));

        let data = self
            .samples
            .lock()
            .map_err(|_| "mic lock poisoned".to_string())?
            .clone();
        if data.is_empty() {
            return Err("No audio captured".into());
        }
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: self.sample_rate.max(8000),
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer =
            hound::WavWriter::create(&path, spec).map_err(|e| format!("create wav: {e}"))?;
        let ch = self.channels.max(1) as usize;
        let frames = data.len() / ch;
        for f in 0..frames {
            let mono: f32 = data[f * ch..(f + 1) * ch].iter().sum::<f32>() / ch as f32;
            let sample = (mono.clamp(-1.0, 1.0) * 32767.0) as i16;
            writer
                .write_sample(sample)
                .map_err(|e| format!("write wav: {e}"))?;
        }
        writer.finalize().map_err(|e| format!("finalize wav: {e}"))?;
        let dur = frames as f32 / self.sample_rate.max(1) as f32;
        Ok((path, dur))
    }
}
