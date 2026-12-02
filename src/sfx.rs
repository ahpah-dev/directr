//! Expanded built-in procedural studio SFX bank (44.1 kHz stereo f32, 46 categorized effects).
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
    // Transitions (10)
    SfxMeta { id: "whoosh", name: "Whoosh", category: "Transition", duration: 0.45 },
    SfxMeta { id: "soft_whoosh", name: "Soft Air Whoosh", category: "Transition", duration: 0.55 },
    SfxMeta { id: "whip", name: "Whip Pan", category: "Transition", duration: 0.24 },
    SfxMeta { id: "zoom_swoosh", name: "Crash Zoom Swoosh", category: "Transition", duration: 0.36 },
    SfxMeta { id: "reverse_cymbal", name: "Reverse Swell", category: "Transition", duration: 0.85 },
    SfxMeta { id: "riser", name: "Tension Riser", category: "Transition", duration: 1.15 },
    SfxMeta { id: "glitch", name: "Digital Glitch", category: "Transition", duration: 0.25 },
    SfxMeta { id: "tape_stop", name: "Tape Stop", category: "Transition", duration: 0.48 },
    SfxMeta { id: "card_slide", name: "Card Slide", category: "Transition", duration: 0.22 },
    SfxMeta { id: "curtain_sweep", name: "Silk Sweep", category: "Transition", duration: 0.65 },
    // Impacts (8)
    SfxMeta { id: "thud", name: "Soft Thud", category: "Impact", duration: 0.28 },
    SfxMeta { id: "boom", name: "Deep Boom", category: "Impact", duration: 0.90 },
    SfxMeta { id: "sub_drop", name: "Sub Bass Drop", category: "Impact", duration: 1.05 },
    SfxMeta { id: "slam", name: "Document Slam", category: "Impact", duration: 0.34 },
    SfxMeta { id: "punch", name: "Tight Punch", category: "Impact", duration: 0.19 },
    SfxMeta { id: "metal_clank", name: "Metallic Hit", category: "Impact", duration: 0.55 },
    SfxMeta { id: "wood_knock", name: "Wood Knock", category: "Impact", duration: 0.16 },
    SfxMeta { id: "jump_boing", name: "Cartoon Spring", category: "Impact", duration: 0.35 },
    // UI & Text (10)
    SfxMeta { id: "pop", name: "Pop In", category: "UI & Text", duration: 0.14 },
    SfxMeta { id: "bubble_pop", name: "Bubble Pop", category: "UI & Text", duration: 0.11 },
    SfxMeta { id: "click", name: "Crisp Click", category: "UI & Text", duration: 0.08 },
    SfxMeta { id: "double_click", name: "Double Click", category: "UI & Text", duration: 0.15 },
    SfxMeta { id: "type_key", name: "Typewriter Key", category: "UI & Text", duration: 0.10 },
    SfxMeta { id: "chime", name: "Idea Chime", category: "UI & Text", duration: 0.70 },
    SfxMeta { id: "ding", name: "Elevator Ding", category: "UI & Text", duration: 0.52 },
    SfxMeta { id: "notify", name: "Clean Ping", category: "UI & Text", duration: 0.38 },
    SfxMeta { id: "counter_tick", name: "Counter Tick", category: "UI & Text", duration: 0.07 },
    SfxMeta { id: "success", name: "Unlock / Success", category: "UI & Text", duration: 0.65 },
    // Foley (10)
    SfxMeta { id: "shutter", name: "Camera Shutter", category: "Foley", duration: 0.18 },
    SfxMeta { id: "paper", name: "Paper Rustle", category: "Foley", duration: 0.35 },
    SfxMeta { id: "page_turn", name: "Page Flip", category: "Foley", duration: 0.30 },
    SfxMeta { id: "chalk", name: "Chalk Scratch", category: "Foley", duration: 0.25 },
    SfxMeta { id: "pen_write", name: "Marker Scribble", category: "Foley", duration: 0.28 },
    SfxMeta { id: "footstep", name: "Footstep", category: "Foley", duration: 0.16 },
    SfxMeta { id: "cloth_swish", name: "Sleeve Swish", category: "Foley", duration: 0.22 },
    SfxMeta { id: "coins", name: "Coin Clink", category: "Foley", duration: 0.34 },
    SfxMeta { id: "projector", name: "Film Reel Click", category: "Foley", duration: 0.24 },
    SfxMeta { id: "snap", name: "Finger Snap", category: "Foley", duration: 0.12 },
    // Atmosphere & Stings (8)
    SfxMeta { id: "vinyl_crackle", name: "Vinyl Warmth", category: "Atmosphere", duration: 1.50 },
    SfxMeta { id: "room_tone", name: "Studio Room Hum", category: "Atmosphere", duration: 1.60 },
    SfxMeta { id: "neon_buzz", name: "Neon Transformer", category: "Atmosphere", duration: 1.10 },
    SfxMeta { id: "wind_gust", name: "Cold Wind Gust", category: "Atmosphere", duration: 1.40 },
    SfxMeta { id: "mystery_sting", name: "Dark Mystery Chord", category: "Stings", duration: 1.25 },
    SfxMeta { id: "reveal_chord", name: "Bright Reveal Pad", category: "Stings", duration: 1.10 },
    SfxMeta { id: "alarm_blip", name: "Radar Blip", category: "Stings", duration: 0.32 },
    SfxMeta { id: "static_burst", name: "TV Static Burst", category: "Stings", duration: 0.20 },
];

pub fn meta(id: &str) -> Option<&'static SfxMeta> {
    SFX_PACK.iter().find(|s| s.id == id)
}

fn noise(state: &mut u64) -> f32 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let v = ((*state >> 33) as u32) as f32 / (u32::MAX as f32);
    v * 2.0 - 1.0
}

fn synth(id: &str) -> Vec<f32> {
    let dur = meta(id).map_or(0.3, |m| m.duration);
    let n = (dur * RATE as f32) as usize;
    let mut out = vec![0.0f32; n * 2];
    let mut rng = 0x9E37_79B9_7F4A_7C15u64
        ^ id.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    let mut phase = 0.0f32;
    let mut phase2 = 0.0f32;
    let mut phase3 = 0.0f32;
    let tau = std::f32::consts::TAU;

    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let u = (t / dur).clamp(0.0, 1.0);
        let s = match id {
            "whoosh" | "soft_whoosh" | "curtain_sweep" => {
                let pow = if id == "whoosh" { 0.85 } else { 1.45 };
                let env = (u * std::f32::consts::PI).sin().powf(pow);
                let cut = if id == "curtain_sweep" {
                    0.02 + 0.08 * (1.0 - (2.0 * u - 1.0).abs())
                } else {
                    0.03 + 0.22 * (1.0 - (2.0 * u - 1.0).abs())
                };
                let x = noise(&mut rng);
                lp += (x - lp) * cut;
                lp2 += (lp - lp2) * (cut * 0.7);
                (lp - lp2 * 0.5) * env * 1.4
            }
            "whip" | "zoom_swoosh" => {
                let env = (u * std::f32::consts::PI).sin().powf(0.7);
                let freq = if id == "whip" { 180.0 + 720.0 * (1.0 - u) } else { 110.0 + 860.0 * u };
                phase += tau * freq / RATE as f32;
                let x = noise(&mut rng);
                lp += (x - lp) * 0.35;
                (phase.sin() * 0.35 + lp * 0.75) * env * 0.9
            }
            "reverse_cymbal" => {
                let env = u.powf(3.0) * if u > 0.94 { (1.0 - u) / 0.06 } else { 1.0 };
                let x = noise(&mut rng);
                lp += (x - lp) * 0.45;
                (x - lp * 0.5) * env * 0.7
            }
            "riser" => {
                let freq = 110.0 + 980.0 * u * u;
                phase += tau * freq / RATE as f32;
                let env = u.powf(1.8) * (1.0 - (u - 0.96).max(0.0) * 25.0).max(0.0);
                let x = noise(&mut rng);
                lp += (x - lp) * (0.02 + 0.22 * u);
                (phase.sin() * 0.35 + lp * 0.8) * env * 0.65
            }
            "glitch" | "static_burst" => {
                let step = ((t * 65.0).floor() as u64).wrapping_mul(2654435761);
                let hold = ((step % 100) as f32 / 50.0) - 1.0;
                let env = if id == "static_burst" { (1.0 - u).powf(0.6) } else { (1.0 - u) * if ((t * 40.0) as i32) % 3 == 0 { 0.2 } else { 1.0 } };
                (hold * 0.45 + noise(&mut rng) * 0.4) * env * 0.6
            }
            "tape_stop" => {
                let freq = (420.0 * (1.0 - u).powf(1.6)).max(24.0);
                phase += tau * freq / RATE as f32;
                let env = (1.0 - u).powf(0.5);
                phase.sin() * 0.6 * env
            }
            "card_slide" | "cloth_swish" => {
                let env = (u * std::f32::consts::PI).sin().powf(1.2);
                let x = noise(&mut rng);
                lp += (x - lp) * 0.25;
                (lp - lp2 * 0.8) * env * 0.85
            }
            "pop" | "bubble_pop" => {
                let base = if id == "bubble_pop" { 420.0 } else { 260.0 };
                let freq = base + 440.0 * (-u * 18.0).exp();
                phase += tau * freq / RATE as f32;
                let env = (-u * 22.0).exp() * (u * 90.0).min(1.0);
                phase.sin() * env * 0.75
            }
            "thud" | "slam" | "punch" => {
                let top = if id == "slam" { 180.0 } else { 145.0 };
                let freq = top * (-u * 11.0).exp() + 44.0;
                phase += tau * freq / RATE as f32;
                let env = (-u * if id == "punch" { 16.0 } else { 11.0 }).exp() * (u * 180.0).min(1.0);
                (phase.sin() * 0.78 + noise(&mut rng) * (-u * 30.0).exp() * 0.35) * env * 0.9
            }
            "boom" | "sub_drop" => {
                let start_f = if id == "sub_drop" { 92.0 } else { 112.0 };
                let freq = start_f * (-u * 4.2).exp() + 30.0;
                phase += tau * freq / RATE as f32;
                let env = (-u * 3.4).exp() * (u * 120.0).min(1.0);
                let x = noise(&mut rng);
                lp += (x - lp) * 0.04;
                (phase.sin() * 0.9 + lp * (-u * 8.0).exp() * 0.45) * env * 0.92
            }
            "metal_clank" | "coins" => {
                let env = (-u * if id == "coins" { 10.0 } else { 6.0 }).exp() * (u * 200.0).min(1.0);
                let f1 = if id == "coins" { 2400.0 } else { 620.0 };
                ((t * f1 * tau).sin() * 0.5 + (t * f1 * 1.47 * tau).sin() * 0.35 + (t * f1 * 2.13 * tau).sin() * 0.2) * env * 0.65
            }
            "wood_knock" | "footstep" => {
                let freq = if id == "wood_knock" { 290.0 } else { 130.0 } * (-u * 22.0).exp() + 55.0;
                phase += tau * freq / RATE as f32;
                let env = (-u * 19.0).exp() * (u * 210.0).min(1.0);
                (phase.sin() * 0.7 + noise(&mut rng) * (-u * 40.0).exp() * 0.3) * env * 0.75
            }
            "jump_boing" => {
                let freq = 220.0 + 340.0 * u * (1.0 - 0.3 * (t * 28.0).sin());
                phase += tau * freq / RATE as f32;
                phase.sin() * (1.0 - u) * 0.65
            }
            "shutter" | "projector" => {
                let c1 = (-t * 240.0).exp();
                let c2 = if t > 0.06 { (-(t - 0.06) * 200.0).exp() } else { 0.0 };
                let click = (t * 2200.0 * tau).sin() * 0.3;
                (noise(&mut rng) * 0.7 + click) * (c1 + c2 * 0.85) * 0.85
            }
            "click" | "counter_tick" | "snap" => {
                let env = (-u * 38.0).exp();
                ((t * if id == "snap" { 1450.0 } else { 1900.0 } * tau).sin() * 0.45 + noise(&mut rng) * 0.55) * env * 0.65
            }
            "double_click" => {
                let e1 = (-t * 140.0).exp();
                let e2 = if t > 0.065 { (-(t - 0.065) * 140.0).exp() } else { 0.0 };
                ((t * 1850.0 * tau).sin() * 0.5 + noise(&mut rng) * 0.4) * (e1 + e2 * 0.8) * 0.6
            }
            "type_key" => {
                let env = (-u * 32.0).exp();
                let x = noise(&mut rng);
                lp += (x - lp) * 0.35;
                (lp * 0.7 + (t * 950.0 * tau).sin() * 0.3) * env * 0.7
            }
            "chime" | "ding" | "notify" => {
                let f = if id == "ding" { 1046.5 } else if id == "notify" { 784.0 } else { 880.0 };
                let env = (-u * 4.5).exp() * (u * 140.0).min(1.0);
                ((t * f * tau).sin() + (t * f * 1.5 * tau).sin() * 0.45 + (t * f * 2.0 * tau).sin() * 0.2) * env * 0.35
            }
            "success" => {
                let n1 = (t * 523.25 * tau).sin() * if t < 0.22 { 1.0 } else { 0.3 };
                let n2 = if t >= 0.14 { (t * 659.25 * tau).sin() * (-(t - 0.14) * 5.0).exp() } else { 0.0 };
                let n3 = if t >= 0.28 { (t * 783.99 * tau).sin() * (-(t - 0.28) * 4.5).exp() } else { 0.0 };
                (n1 * 0.3 + n2 * 0.4 + n3 * 0.45) * 0.55
            }
            "paper" | "page_turn" => {
                let env = (u * std::f32::consts::PI).sin() * (0.6 + 0.4 * (t * 45.0).sin());
                let x = noise(&mut rng);
                lp += (x - lp) * 0.35;
                (x - lp) * env * 0.48
            }
            "chalk" | "pen_write" => {
                let env = (u * std::f32::consts::PI).sin();
                let x = noise(&mut rng);
                lp += (x - lp) * 0.2;
                ((x - lp) * 0.8 + (t * 2600.0 * tau).sin() * 0.12) * env * 0.4
            }
            "vinyl_crackle" => {
                let env = (u * std::f32::consts::PI).sin().powf(0.4);
                let pop = if ((t * 17.0).fract() < 0.015) && noise(&mut rng) > 0.7 { noise(&mut rng) * 0.5 } else { 0.0 };
                let x = noise(&mut rng);
                lp += (x - lp) * 0.05;
                (lp * 0.15 + pop) * env * 0.45
            }
            "room_tone" | "wind_gust" => {
                let env = (u * std::f32::consts::PI).sin().powf(0.8);
                let x = noise(&mut rng);
                lp += (x - lp) * if id == "room_tone" { 0.02 } else { 0.03 + 0.04 * (u * std::f32::consts::PI).sin() };
                lp * env * 0.45
            }
            "neon_buzz" => {
                let env = (u * std::f32::consts::PI).sin().powf(0.5);
                ((t * 120.0 * tau).sin() * 0.45 + (t * 240.0 * tau).sin() * 0.25 + (t * 360.0 * tau).sin() * 0.12) * env * 0.32
            }
            "mystery_sting" => {
                let env = (-u * 2.2).exp() * (u * 20.0).min(1.0);
                phase += tau * 146.83 / RATE as f32;
                phase2 += tau * 174.61 / RATE as f32;
                phase3 += tau * 207.65 / RATE as f32;
                (phase.sin() * 0.45 + phase2.sin() * 0.35 + phase3.sin() * 0.3) * env * 0.45
            }
            "reveal_chord" => {
                let env = (-u * 2.4).exp() * (u * 24.0).min(1.0);
                phase += tau * 261.63 / RATE as f32;
                phase2 += tau * 329.63 / RATE as f32;
                phase3 += tau * 392.00 / RATE as f32;
                (phase.sin() * 0.4 + phase2.sin() * 0.35 + phase3.sin() * 0.3) * env * 0.45
            }
            "alarm_blip" => {
                let env = (-u * 9.0).exp() * (u * 120.0).min(1.0);
                (t * 1320.0 * tau).sin() * env * 0.45
            }
            _ => 0.0,
        };
        let s = s.clamp(-1.0, 1.0);
        out[i * 2] = s;
        out[i * 2 + 1] = s;
    }
    out
}

pub fn samples(id: &str) -> Option<Arc<Vec<f32>>> {
    meta(id)?;
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Vec<f32>>>>> = OnceLock::new();
    let mut map = CACHE.get_or_init(Default::default).lock().ok()?;
    Some(map.entry(id.to_string()).or_insert_with(|| Arc::new(synth(id))).clone())
}
