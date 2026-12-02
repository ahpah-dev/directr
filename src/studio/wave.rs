//! Waveform peaks for WAV files and built-in procedural SFX, cached by key.
use directr::sfx;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub struct Wave {
    pub dur: f32,
    pub peaks: Vec<f32>,
}

const BUCKETS: usize = 900;

pub fn get_audio(file: &str, sfx_id: &str) -> Option<Arc<Wave>> {
    if !sfx_id.is_empty() {
        return get_sfx(sfx_id);
    }
    get(file)
}

pub fn get_sfx(id: &str) -> Option<Arc<Wave>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Wave>>>>> = OnceLock::new();
    let mut c = CACHE.get_or_init(Default::default).lock().ok()?;
    c.entry(id.to_string())
        .or_insert_with(|| {
            let s = sfx::samples(id)?;
            let frames = s.len() / 2;
            if frames == 0 {
                return None;
            }
            let buckets = BUCKETS.min(frames).max(24);
            let mut peaks = vec![0f32; buckets];
            for f in 0..frames {
                let b = (f * buckets / frames).min(buckets - 1);
                peaks[b] = peaks[b].max(s[f * 2].abs());
            }
            Some(Arc::new(Wave { dur: frames as f32 / sfx::RATE as f32, peaks }))
        })
        .clone()
}

pub fn get(path: &str) -> Option<Arc<Wave>> {
    if path.is_empty() {
        return None;
    }
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Wave>>>>> = OnceLock::new();
    let mut c = CACHE.get_or_init(Default::default).lock().ok()?;
    c.entry(path.to_string()).or_insert_with(|| load(path).map(Arc::new)).clone()
}

fn load(path: &str) -> Option<Wave> {
    let mut r = hound::WavReader::open(path).ok()?;
    let spec = r.spec();
    let ch = spec.channels.max(1) as usize;
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().filter_map(Result::ok).collect(),
        hound::SampleFormat::Int => {
            let max = (1i64 << (spec.bits_per_sample - 1)) as f32;
            r.samples::<i32>().filter_map(Result::ok).map(|v| v as f32 / max).collect()
        }
    };
    let frames = samples.len() / ch;
    if frames == 0 {
        return None;
    }
    let mut peaks = vec![0f32; BUCKETS];
    for f in 0..frames {
        let b = f * BUCKETS / frames;
        peaks[b] = peaks[b].max(samples[f * ch].abs());
    }
    Some(Wave { dur: frames as f32 / spec.sample_rate.max(1) as f32, peaks })
}
