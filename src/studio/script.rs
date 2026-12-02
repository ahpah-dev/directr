//! Script -> shot list: one sentence becomes one scene with timing, camera, light and a caption.
use directr::scene::{Bg, Item, Scene};

pub const MOODS: [&str; 4] = ["Calm documentary", "Friendly explainer", "Fast and fun", "Dark mystery"];
pub const SPEEDS: [(&str, f32); 3] = [("Slow", 2.0), ("Normal", 2.5), ("Fast", 3.2)];

fn sentences(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for ch in text.chars() {
        if ch == '\n' && !cur.trim().is_empty() {
            out.push(std::mem::take(&mut cur));
        } else if ch == '\n' {
            continue;
        } else {
            cur.push(ch);
            if matches!(ch, '.' | '!' | '?') {
                out.push(std::mem::take(&mut cur));
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    // long sentences split at a comma or "and" near the middle
    out.into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .flat_map(|s| {
            let words: Vec<&str> = s.split_whitespace().collect();
            if words.len() <= 18 {
                return vec![s];
            }
            let mid = words.len() / 2;
            let cut = (1..words.len() - 1)
                .filter(|&i| words[i - 1].ends_with(',') || words[i] == "and")
                .min_by_key(|&i| i.abs_diff(mid))
                .unwrap_or(mid);
            vec![words[..cut].join(" "), words[cut..].join(" ")]
        })
        .collect()
}

pub fn shots(text: &str, mood: usize, speed: usize) -> Vec<Scene> {
    let wps = SPEEDS[speed.min(2)].1;
    let cams: [&[&str]; 4] = [&["push_in", "pull_out", "pan_left", "push_in"], &["pan_right", "push_in", "pan_left", "pull_out"], &["crash_zoom", "shake", "handheld", "push_in"], &["push_in", "handheld", "tilt_up", "push_in"]];
    let bgs = ["paper", "day", "sunset", "night"];
    let lights = ["morning", "day", "neon", "night"];
    sentences(text)
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let low = line.to_lowercase();
            let words = line.split_whitespace().count() as f32;
            let dur = (words / wps + if line.ends_with('?') { 0.5 } else { 0.0 }).max(1.2);
            let has = |ks: &[&str]| ks.iter().any(|k| low.contains(k));
            let light = if has(&["night", "dark", "moon"]) {
                "night"
            } else if has(&["fire", "burn", "flame"]) {
                "fire"
            } else if has(&["sunset", "evening"]) {
                "sunset"
            } else if has(&["morning", "sunrise", "dawn"]) {
                "morning"
            } else {
                lights[mood.min(3)]
            };
            let camera = if has(&["run", "crash", "hit", "explod", "chase", "fight"]) { "shake" } else { cams[mood.min(3)][i % 4] };
            let mut sc = Scene {
                duration: dur,
                bg: Some(Bg::One(if light == "night" { "night" } else { bgs[mood.min(3)] }.into())),
                ground: Some(0.8),
                light: light.into(),
                camera: camera.into(),
                transition: if i == 0 { "cut" } else { "crossfade" }.into(),
                ..Scene::default()
            };
            sc.item.push(Item { kind: "text".into(), text: line, at: [0.5, 0.88], size: 3.6, color: "#fff2b0".into(), anim: "fade_in".into(), dur: 0.35, ..Item::default() });
            sc
        })
        .collect()
}
