//! Script -> shot list: one sentence becomes one directed shot with captions, camera, light and style.
use directr::scene::{Bg, Item, Scene};
use directr::styles::{light_preset, style_by_id};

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
    out.into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .flat_map(|s| {
            let words: Vec<&str> = s.split_whitespace().collect();
            if words.len() <= 16 {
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

pub fn shots(text: &str, mood: usize, speed: usize, style_id: &str) -> Vec<Scene> {
    let wps = SPEEDS[speed.min(2)].1;
    let cams: [&[&str]; 4] = [
        &["slow_push", "pull_out", "pan_left", "push_in"],
        &["pan_right", "push_in", "pan_left", "pull_out"],
        &["crash_zoom", "shake", "whip_pan", "push_in"],
        &["slow_push", "handheld", "tilt_up", "dolly_zoom"],
    ];
    let st_style = style_by_id(style_id);
    let lights = ["natural_doc", "day", "neon", "blinds"];
    sentences(text)
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let low = line.to_lowercase();
            let words = line.split_whitespace().count() as f32;
            let dur = (words / wps + if line.ends_with('?') { 0.45 } else { 0.25 }).max(1.5);
            let has = |ks: &[&str]| ks.iter().any(|k| low.contains(k));
            let light_id = if has(&["night", "dark", "moon"]) {
                "moonlight"
            } else if has(&["fire", "burn", "flame", "crash"]) {
                "fire"
            } else if has(&["sunset", "evening"]) {
                "sunset"
            } else if has(&["morning", "sunrise", "dawn"]) {
                "morning"
            } else if has(&["secret", "mystery", "shadow"]) {
                "blinds"
            } else {
                lights[mood.min(3)]
            };
            let lp = light_preset(light_id);
            let camera = if has(&["run", "crash", "hit", "explod", "chase", "fight"]) {
                "crash_zoom"
            } else {
                cams[mood.min(3)][i % 4]
            };

            let mut items = vec![];
            if i == 0 {
                items.push(Item {
                    kind: "character".into(),
                    sprite: if mood == 3 { "detective" } else { "executive" }.into(),
                    at: [0.5, 0.84],
                    size: 1.15,
                    color: "#1e293b".into(),
                    anim: "pop_in".into(),
                    action: "head_tilt".into(),
                    shadow: true,
                    catch_light: true,
                    ..Item::default()
                });
            }
            items.push(Item {
                kind: "text".into(),
                text: line.clone(),
                at: [0.5, 0.86],
                size: 4.4,
                font: "sans".into(),
                color: st_style.text_col.into(),
                highlight_color: st_style.highlight_bg.into(),
                highlight_text: st_style.highlight_fg.into(),
                anim: "fade_in".into(),
                dur: 0.35,
                shadow: true,
                word_lock: true,
                ..Item::default()
            });

            Scene {
                duration: dur,
                script_line: line,
                bg: Some(Bg::Two([st_style.bg_top.into(), st_style.bg_bot.into()])),
                ground: st_style.ground,
                ground_color: st_style.ground_col.into(),
                light: lp.id.into(),
                light_pos: lp.pos,
                light_color: lp.color.into(),
                light_intensity: lp.intensity,
                light_ambient: lp.ambient,
                light_radius: lp.radius,
                light_pattern: lp.pattern.into(),
                camera: camera.into(),
                transition: if i == 0 { "fade" } else { "crossfade" }.into(),
                item: items,
                ..Scene::default()
            }
        })
        .collect()
}
