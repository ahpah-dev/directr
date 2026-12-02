//! Audio mixing + cached voice speech envelope extraction (44.1 kHz stereo f32).
use crate::scene::Project;
use crate::sfx;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const SAMPLE_RATE: u32 = sfx::RATE;
const RATE: u32 = SAMPLE_RATE;

/// Precomputed 40 Hz (25ms/bin) normalized speech RMS envelope for lip-sync & word-locked captions.
#[derive(Clone)]
pub struct AudioEnvelope {
    pub bins_per_sec: f32,
    pub duration: f32,
    pub rms: Vec<f32>,
}

impl AudioEnvelope {
    pub fn at(&self, local_t: f32) -> f32 {
        if local_t < 0.0 || local_t >= self.duration || self.rms.is_empty() {
            return 0.0;
        }
        let idx = ((local_t * self.bins_per_sec) as usize).min(self.rms.len() - 1);
        self.rms[idx]
    }
}

pub fn load_envelope(path: &str) -> Option<Arc<AudioEnvelope>> {
    if path.trim().is_empty() {
        return None;
    }
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<AudioEnvelope>>>>> = OnceLock::new();
    let mut c = CACHE.get_or_init(Default::default).lock().ok()?;
    c.entry(path.to_string())
        .or_insert_with(|| {
            let mut r = hound::WavReader::open(path).ok()?;
            let spec = r.spec();
            let ch = spec.channels.max(1) as usize;
            let samples: Vec<f32> = match spec.sample_format {
                hound::SampleFormat::Float => r.samples::<f32>().collect::<Result<_, _>>().ok()?,
                hound::SampleFormat::Int => {
                    let max = (1i64 << (spec.bits_per_sample - 1)) as f32;
                    r.samples::<i32>().map(|s| s.map(|v| v as f32 / max)).collect::<Result<_, _>>().ok()?
                }
            };
            let frames = samples.len() / ch;
            let sr = spec.sample_rate.max(1) as f32;
            let bins_per_sec = 40.0f32;
            let bin_frames = ((sr / bins_per_sec).round() as usize).max(1);
            let mut rms = Vec::with_capacity(frames / bin_frames + 1);
            let mut peak = 0.05f32;
            for chunk in samples.chunks(bin_frames * ch) {
                let mut sum_sq = 0.0f32;
                let mut cnt = 0usize;
                for frame in chunk.chunks(ch) {
                    let mono = frame.iter().sum::<f32>() / ch as f32;
                    sum_sq += mono * mono;
                    cnt += 1;
                }
                let val = (sum_sq / cnt.max(1) as f32).sqrt();
                if val > peak {
                    peak = val;
                }
                rms.push(val);
            }
            for v in &mut rms {
                *v = (*v / peak).clamp(0.0, 1.0);
            }
            Some(Arc::new(AudioEnvelope {
                bins_per_sec,
                duration: frames as f32 / sr,
                rms,
            }))
        })
        .clone()
}

/// Returns active speech amplitude (0.0..1.0) across all `voice` tracks at global time `t`.
pub fn voice_amplitude_at(p: &Project, t: f32) -> f32 {
    let mut amp = 0.0f32;
    for a in &p.audio {
        if a.muted || a.lane != "voice" || a.file.is_empty() {
            continue;
        }
        if t >= a.start {
            if let Some(env) = load_envelope(&a.file) {
                amp = amp.max(env.at(t - a.start) * a.volume);
            }
        }
    }
    amp.clamp(0.0, 1.0)
}

/// Returns active spoken progress 0.0..1.0 inside any `voice` clip overlapping `[scene_start, scene_start + scene_dur]`.
pub fn voice_progress_in_scene(p: &Project, global_t: f32, scene_start: f32, scene_dur: f32) -> Option<f32> {
    let mut best: Option<(f32, f32, f32)> = None; // (overlap, clip_start, clip_dur)
    let scene_end = scene_start + scene_dur;
    for a in &p.audio {
        if a.muted || a.lane != "voice" || a.file.is_empty() {
            continue;
        }
        if let Some(env) = load_envelope(&a.file) {
            let clip_end = a.start + env.duration;
            let ov = clip_end.min(scene_end) - a.start.max(scene_start);
            if ov > 0.08 && global_t >= a.start && global_t <= clip_end {
                if best.map_or(true, |(b_ov, _, _)| ov > b_ov) {
                    best = Some((ov, a.start, env.duration.max(0.1)));
                }
            }
        }
    }
    best.map(|(_, cs, cd)| ((global_t - cs) / cd).clamp(0.0, 1.0))
}

/// Mixed interleaved stereo samples, or None when the project has no active audio tracks.
pub fn samples(p: &Project) -> Result<Option<Vec<i16>>, String> {
    let active: Vec<_> = p.audio.iter().filter(|a| !a.muted && (!a.file.is_empty() || !a.sfx.is_empty())).collect();
    if active.is_empty() {
        return Ok(None);
    }
    let has_solo = active.iter().any(|a| a.solo);
    let n = (p.duration() * RATE as f32) as usize;
    let mut buf = vec![0f32; n * 2];

    for a in active {
        if has_solo && !a.solo {
            continue;
        }
        let start = (a.start.max(0.0) * RATE as f32) as usize;
        if !a.sfx.is_empty() {
            if let Some(s) = sfx::samples(&a.sfx) {
                let frames = s.len() / 2;
                for i in 0..frames {
                    let o = start + i;
                    if o >= n {
                        break;
                    }
                    buf[o * 2] += s[i * 2] * a.volume;
                    buf[o * 2 + 1] += s[i * 2 + 1] * a.volume;
                }
            }
            continue;
        }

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
        let len = (frames as u64 * RATE as u64 / spec.sample_rate.max(1) as u64) as usize;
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
    Ok(Some(buf.into_iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16).collect()))
}

/// Write the mix as a WAV file. Returns None when the project has no audio tracks.
pub fn mix(p: &Project, out: &str) -> Result<Option<()>, String> {
    let Some(buf) = samples(p)? else { return Ok(None) };
    let spec = hound::WavSpec { channels: 2, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(out, spec).map_err(|e| format!("{out}: {e}"))?;
    for s in buf {
        w.write_sample(s).map_err(|e| e.to_string())?;
    }
    w.finalize().map_err(|e| e.to_string())?;
    Ok(Some(()))
}
