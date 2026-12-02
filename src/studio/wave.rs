//! WAV waveform peaks, cached per path.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub struct Wave {
    pub dur: f32,
    pub peaks: Vec<f32>, // 0..1, fixed bucket count over the whole file
}

const BUCKETS: usize = 1500;

pub fn get(path: &str) -> Option<Arc<Wave>> {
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
