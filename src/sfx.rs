//! Built-in procedural sound effect synthesizer (44.1 kHz stereo f32).
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const RATE: u32 = 44100;

#[derive(Clone, Copy)]
pub struct SfxMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub duration: f32,
}

pub const SFX_PACK: &[SfxMeta] = &[
    SfxMeta { id: "whoosh", name: "Whoosh", category: "Transition", duration: 0.45 },
    SfxMeta { id: "soft_whoosh", name: "Soft Air Whoosh", category: "Transition", duration: 0.55 },
    SfxMeta { id: "pop", name: "Pop In", category: "UI & Text", duration: 0.14 },
    SfxMeta { id: "thud", name: "Soft Thud", category: "Impact", duration: 0.28 },
    SfxMeta { id: "boom", name: "Deep Boom", category: "Impact", duration: 0.90 },
    SfxMeta { id: "shutter", name: "Camera Shutter", category: "Foley", duration: 0.18 },
    SfxMeta { id: "click", name: "Crisp Click", category: "UI & Text", duration: 0.08 },
    SfxMeta { id: "type_key", name: "Typewriter Key", category: "UI & Text", duration: 0.10 },
    SfxMeta { id: "chime", name: "Idea Chime", category: "UI & Text", duration: 0.70 },
    SfxMeta { id: "riser", name: "Tension Riser", category: "Transition", duration: 1.10 },
    SfxMeta { id: "paper", name: "Paper Rustle", category: "Foley", duration: 0.35 },
    SfxMeta { id: "chalk", name: "Chalk Scratch", category: "Foley", duration: 0.25 },
    SfxMeta { id: "footstep", name: "Footstep", category: "Foley", duration: 0.16 },
    SfxMeta { id: "glitch", name: "Digital Glitch", category: "Transition", duration: 0.25 },
];

pub fn meta(id: &str) -> Option<&'static SfxMeta> {
    SFX_PACK.iter().find(|s| s.id == id)
}

/// Deterministic LCG pseudo-random noise in -1.0..1.0.
fn noise(state: &mut u64) -> f32 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let v = ((*state >> 33) as u32) as f32 / (u32::MAX as f32);
    v * 2.0 - 1.0
}

fn synth(id: &str) -> Vec<f32> {
    let dur = meta(id).map_or(0.3, |m| m.duration);
    let n = (dur * RATE as f32) as usize;
    let mut out = vec![0.0f32; n * 2];
    let mut rng = 0x9E37_79B9_7F4A_7C15u64 ^ (id.len() as u64 * 1337);
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    let mut phase = 0.0f32;

    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let u = (t / dur).clamp(0.0, 1.0);
        let s = match id {
            "whoosh" | "soft_whoosh" => {
                let env = (u * std::f32::consts::PI).sin().powf(if id == "soft_whoosh" { 1.4 } else { 0.85 });
                let cutoff = if id == "soft_whoosh" { 0.03 + 0.11 * (1.0 - (2.0 * u - 1.0).abs()) } else { 0.04 + 0.24 * (1.0 - (2.0 * u - 1.0).abs()) };
                let x = noise(&mut rng);
                lp += (x - lp) * cutoff;
                lp2 += (lp - lp2) * (cutoff * 0.7);
                (lp - lp2 * 0.5) * env * 1.4
            }
            "pop" => {
                let freq = 260.0 + 420.0 * (-u * 18.0).exp();
                phase += std::f32::consts::TAU * freq / RATE as f32;
                let env = (-u * 22.0).exp() * (u * 80.0).min(1.0);
                phase.sin() * env * 0.75
            }
            "thud" => {
                let freq = 140.0 * (-u * 10.0).exp() + 45.0;
                phase += std::f32::consts::TAU * freq / RATE as f32;
                let env = (-u * 12.0).exp() * (u * 160.0).min(1.0);
                (phase.sin() * 0.8 + noise(&mut rng) * (-u * 35.0).exp() * 0.2) * env * 0.9
            }
            "boom" => {
                let freq = 110.0 * (-u * 5.0).exp() + 34.0;
                phase += std::f32::consts::TAU * freq / RATE as f32;
                let env = (-u * 3.8).exp() * (u * 120.0).min(1.0);
                let x = noise(&mut rng);
                lp += (x - lp) * 0.04;
                (phase.sin() * 0.85 + lp * (-u * 8.0).exp() * 0.5) * env * 0.9
            }
            "shutter" => {
                let c1 = (-t * 240.0).exp();
                let c2 = if t > 0.06 { (-(t - 0.06) * 200.0).exp() } else { 0.0 };
                let x = noise(&mut rng);
                let click = (t * 2200.0 * std::f32::consts::TAU).sin() * 0.3;
                (x * 0.7 + click) * (c1 + c2 * 0.85) * 0.85
            }
            "click" => {
                let env = (-u * 36.0).exp();
                ((t * 1800.0 * std::f32::consts::TAU).sin() * 0.5 + noise(&mut rng) * 0.5) * env * 0.65
            }
            "type_key" => {
                let env = (-u * 32.0).exp();
                let x = noise(&mut rng);
                lp += (x - lp) * 0.35;
                (lp * 0.7 + (t * 950.0 * std::f32::consts::TAU).sin() * 0.3) * env * 0.7
            }
            "chime" => {
                let env = (-u * 4.5).exp() * (u * 140.0).min(1.0);
                let a = (t * 880.0 * std::f32::consts::TAU).sin();
                let b = (t * 1318.5 * std::f32::consts::TAU).sin() * 0.5;
                let c = (t * 1760.0 * std::f32::consts::TAU).sin() * 0.25;
                (a + b + c) * env * 0.35
            }
            "riser" => {
                let freq = 120.0 + 950.0 * u * u;
                phase += std::f32::consts::TAU * freq / RATE as f32;
                let env = u.powf(1.8) * (1.0 - (u - 0.96).max(0.0) * 25.0).max(0.0);
                let x = noise(&mut rng);
                lp += (x - lp) * (0.02 + 0.2 * u);
                (phase.sin() * 0.35 + lp * 0.8) * env * 0.65
            }
            "paper" => {
                let env = (u * std::f32::consts::PI).sin() * (0.6 + 0.4 * (t * 45.0).sin());
                let x = noise(&mut rng);
                lp += (x - lp) * 0.35;
                (x - lp) * env * 0.45
            }
            "chalk" => {
                let env = (u * std::f32::consts::PI).sin();
                let x = noise(&mut rng);
                lp += (x - lp) * 0.2;
                ((x - lp) * 0.8 + (t * 2800.0 * std::f32::consts::TAU).sin() * 0.15) * env * 0.4
            }
            "footstep" => {
                let freq = 130.0 * (-u * 22.0).exp() + 50.0;
                phase += std::f32::consts::TAU * freq / RATE as f32;
                let env = (-u * 18.0).exp() * (u * 200.0).min(1.0);
                (phase.sin() * 0.7 + noise(&mut rng) * (-u * 40.0).exp() * 0.3) * env * 0.75
            }
            "glitch" => {
                let step = ((t * 60.0).floor() as u64).wrapping_mul(2654435761);
                let hold = ((step % 100) as f32 / 50.0) - 1.0;
                let env = (1.0 - u) * if ((t * 40.0) as i32) % 3 == 0 { 0.2 } else { 1.0 };
                (hold * 0.45 + noise(&mut rng) * 0.35) * env * 0.65
            }
            _ => 0.0,
        };
        let s = s.clamp(-1.0, 1.0);
        out[i * 2] = s;
        out[i * 2 + 1] = s;
    }
    out
}

/// Get cached stereo f32 samples (44.1 kHz) for a built-in SFX id.
pub fn samples(id: &str) -> Option<Arc<Vec<f32>>> {
    meta(id)?;
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Vec<f32>>>>> = OnceLock::new();
    let mut map = CACHE.get_or_init(Default::default).lock().ok()?;
    Some(map.entry(id.to_string()).or_insert_with(|| Arc::new(synth(id))).clone())
}
