//! Project model, camera/lighting engine, procedural characters & per-frame renderer.
use crate::canvas::{hex, lerp_rgb, BlendMode, Canvas, Rgb};
use crate::data::{palette_char, sprite, FONT};
use crate::fonts::FontKind;
use crate::styles::{light_preset, style_by_id};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Video {
    pub width: usize,
    pub height: usize,
    pub fps: u32,
    pub style: String, // documentary | paper | doll | shadow | chalk | neon | ember | pixel | toon | voxel | dino_city | blank | sketch | crt
}
impl Default for Video {
    fn default() -> Self {
        Video { width: 1280, height: 720, fps: 30, style: "documentary".into() }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    pub file: String, // 16-bit/float WAV (empty when using built-in `sfx`)
    pub start: f32,
    pub volume: f32,
    pub lane: String,  // voice | music | sfx
    pub sfx: String,   // built-in SFX id (whoosh, pop, thud, etc.)
    pub label: String, // display label / script line
    pub muted: bool,
    pub solo: bool,
}
impl Default for Audio {
    fn default() -> Self {
        Audio {
            file: String::new(),
            start: 0.0,
            volume: 1.0,
            lane: "voice".into(),
            sfx: String::new(),
            label: String::new(),
            muted: false,
            solo: false,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Bg {
    One(String),
    Two([String; 2]),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CamKeyframe {
    pub time: f32, // seconds inside the scene
    pub x: f32,    // normalized center offset (-0.5..0.5)
    pub y: f32,
    pub zoom: f32,
    pub rotation: f32, // degrees
}
impl Default for CamKeyframe {
    fn default() -> Self {
        CamKeyframe { time: 0.0, x: 0.0, y: 0.0, zoom: 1.0, rotation: 0.0 }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub duration: f32,
    pub title: String,
    pub script_line: String,
    pub bg: Option<Bg>,
    pub ground: Option<f32>,
    pub ground_color: String,
    pub light: String,
    pub light_pos: [f32; 2],
    pub light_color: String,
    pub light_intensity: f32,
    pub light_ambient: f32,
    pub light_radius: f32,
    pub light_pattern: String, // spot | blinds | rim | candle
    pub camera: String,
    pub camera_amount: f32,
    pub camera_rotation: f32,
    pub keyframes: Vec<CamKeyframe>,
    pub transition: String, // cut | fade | crossfade | whip_left | whip_right | zoom_in | wipe_left
    pub item: Vec<Item>,
}
impl Default for Scene {
    fn default() -> Self {
        let lp = light_preset("natural_doc");
        Scene {
            duration: 3.5,
            title: String::new(),
            script_line: String::new(),
            bg: None,
            ground: Some(0.84),
            ground_color: "#16171d".into(),
            light: "natural_doc".into(),
            light_pos: lp.pos,
            light_color: lp.color.into(),
            light_intensity: lp.intensity,
            light_ambient: lp.ambient,
            light_radius: lp.radius,
            light_pattern: lp.pattern.into(),
            camera: "slow_push".into(),
            camera_amount: 0.25,
            camera_rotation: 0.0,
            keyframes: vec![],
            transition: "cut".into(),
            item: vec![],
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub kind: String, // text | character | sprite | image | rect | circle | line | arrow | pie_chart | bar_chart | magnifying_glass
    pub label: String,
    pub at: [f32; 2],
    pub to: Option<[f32; 2]>,
    pub text: String,
    pub sprite: String,
    pub file: String,
    pub art: Vec<String>,
    pub palette: HashMap<String, String>,
    pub color: String,
    pub highlight_color: String,
    pub highlight_text: String,
    pub font: String,        // sans | bold | serif | mono | pixel
    pub frame_style: String, // none | polaroid | taped | rounded | card
    pub blend: String,       // normal | multiply | screen | add | overlay
    pub size: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub thickness: f32,
    pub rotation: f32, // degrees
    pub depth: f32,    // near / far (-5..5)
    pub opacity: f32,  // 0..1
    pub mirror: bool,
    pub shadow: bool,
    pub catch_light: bool,
    pub anim: String,   // none | pop_in | fade_in | slide_in | bounce | wobble | walk | typewriter
    pub action: String, // none | head_tilt | sway | walk | run | jump | wave | point | slump | victory | float | spin
    pub start: f32,
    pub end: Option<f32>,
    pub dur: f32,
    pub wobble: f32,
}
impl Default for Item {
    fn default() -> Self {
        Item {
            kind: String::new(),
            label: String::new(),
            at: [0.5, 0.5],
            to: None,
            text: String::new(),
            sprite: String::new(),
            file: String::new(),
            art: vec![],
            palette: HashMap::new(),
            color: "#ffffff".into(),
            highlight_color: "#dc2626".into(),
            highlight_text: "#ffffff".into(),
            font: "bold".into(),
            frame_style: "none".into(),
            blend: "normal".into(),
            size: 6.0,
            w: 0.2,
            h: 0.2,
            r: 0.06,
            thickness: 3.0,
            rotation: 0.0,
            depth: 0.0,
            opacity: 1.0,
            mirror: false,
            shadow: true,
            catch_light: true,
            anim: "none".into(),
            action: "none".into(),
            start: 0.0,
            end: None,
            dur: 0.5,
            wobble: 0.0,
        }
    }
}

impl Item {
    pub fn display_name(&self, idx: usize) -> String {
        if !self.label.trim().is_empty() {
            return self.label.clone();
        }
        match self.kind.as_str() {
            "text" => {
                let s: String = self.text.chars().take(18).collect();
                if s.is_empty() { format!("Text {}", idx + 1) } else { s }
            }
            "character" => match self.sprite.as_str() {
                "executive" => "Man in suit".into(),
                "detective" => "Detective".into(),
                "presenter" => "Presenter".into(),
                "silhouette" => "Silhouette".into(),
                "dino_director" => "Dino Director".into(),
                "paper_person" => "Paper Person".into(),
                "chalk_person" => "Chalk Figure".into(),
                other => format!("Character ({other})"),
            },
            "sprite" => if self.sprite.is_empty() { format!("Sprite {}", idx + 1) } else { self.sprite.clone() },
            "image" => std::path::Path::new(&self.file).file_stem().map_or("Image".into(), |s| s.to_string_lossy().to_string()),
            "pie_chart" => "Pie chart".into(),
            "bar_chart" => "Bar chart".into(),
            "magnifying_glass" => "Magnifying glass".into(),
            "arrow" => "Arrow".into(),
            "rect" if self.frame_style == "polaroid" => "Polaroid card".into(),
            "rect" => "Rectangle".into(),
            "circle" => "Circle".into(),
            "line" => "Line".into(),
            other => format!("{other} {}", idx + 1),
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default)]
    pub video: Video,
    #[serde(rename = "scene")]
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub audio: Vec<Audio>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<Scene>,
}

impl Project {
    pub fn duration(&self) -> f32 {
        self.scenes.iter().map(|s| s.duration).sum()
    }
}

fn smooth(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}
fn out_back(u: f32) -> f32 {
    let (c1, c3) = (1.70158f32, 2.70158f32);
    1.0 + c3 * (u - 1.0).powi(3) + c1 * (u - 1.0).powi(2)
}

fn bg_colors(b: &Option<Bg>, style_id: &str) -> (Rgb, Rgb) {
    let st = style_by_id(style_id);
    let named = |n: &str| -> (Rgb, Rgb) {
        match n {
            "day" => (hex("#6ec6ff"), hex("#d8f1ff")),
            "sunset" => (hex("#3b1f5c"), hex("#ff9a5a")),
            "night" => (hex("#05061a"), hex("#1b2a55")),
            "paper" => (hex("#efe6d2"), hex("#dfd1b4")),
            "studio" => (hex(st.bg_top), hex(st.bg_bot)),
            "blank" => (hex("#0b0b0e"), hex("#0b0b0e")),
            _ => (hex(st.bg_top), hex(st.bg_bot)),
        }
    };
    match b {
        None => (hex(st.bg_top), hex(st.bg_bot)),
        Some(Bg::Two([a, b])) => (hex(a), hex(b)),
        Some(Bg::One(s)) if s.starts_with('#') => (hex(s), hex(s)),
        Some(Bg::One(s)) => named(s),
    }
}

/// Which scene is on screen at time `t`, and where its camera is.
pub struct View {
    pub idx: usize,
    pub off: f32,
    pub st: f32,
    pub cx: f32,
    pub cy: f32,
    pub z: f32,
    pub rot: f32,
}

pub fn view(p: &Project, t: f32) -> View {
    let (w, h) = (p.video.width.max(1) as f32, p.video.height.max(1) as f32);
    let k = w / 640.0;
    let mut off = 0.0;
    let mut idx = p.scenes.len().saturating_sub(1);
    for (i, s) in p.scenes.iter().enumerate() {
        if t < off + s.duration {
            idx = i;
            break;
        }
        off += s.duration;
    }
    let sc = &p.scenes[idx];
    let st = (t - off).clamp(0.0, sc.duration);
    let prog = smooth(st / sc.duration.max(1e-3));

    let a = sc.camera_amount;
    let (mut cx, mut cy, mut z, mut rot) = (w / 2.0, h / 2.0, 1.0f32, sc.camera_rotation);

    if !sc.keyframes.is_empty() {
        let mut kfs = sc.keyframes.clone();
        kfs.sort_by(|u, v| u.time.total_cmp(&v.time));
        if st <= kfs[0].time {
            cx += kfs[0].x * w;
            cy += kfs[0].y * h;
            z = kfs[0].zoom.max(0.2);
            rot += kfs[0].rotation;
        } else if st >= kfs[kfs.len() - 1].time {
            let last = &kfs[kfs.len() - 1];
            cx += last.x * w;
            cy += last.y * h;
            z = last.zoom.max(0.2);
            rot += last.rotation;
        } else {
            for pair in kfs.windows(2) {
                let (k0, k1) = (&pair[0], &pair[1]);
                if st >= k0.time && st <= k1.time {
                    let f = smooth((st - k0.time) / (k1.time - k0.time).max(1e-4));
                    cx += (k0.x + (k1.x - k0.x) * f) * w;
                    cy += (k0.y + (k1.y - k0.y) * f) * h;
                    z = (k0.zoom + (k1.zoom - k0.zoom) * f).max(0.2);
                    rot += k0.rotation + (k1.rotation - k0.rotation) * f;
                    break;
                }
            }
        }
    } else {
        match sc.camera.as_str() {
            "slow_push" => z = 1.0 + a * 0.55 * prog,
            "push_in" => z = 1.0 + a * prog,
            "pull_out" => z = 1.0 + a - a * prog,
            "pan_left" | "pan_right" => {
                z = 1.0 + a;
                let max = w / 2.0 * (1.0 - 1.0 / z);
                let dir = if sc.camera == "pan_left" { 1.0 } else { -1.0 };
                cx += dir * max * (1.0 - 2.0 * prog);
            }
            "whip_pan" => {
                z = 1.0 + a * 0.6;
                let u = ((st / 0.45).min(1.0)).powi(3);
                let max = w / 2.0 * (1.0 - 1.0 / z);
                cx += max * (1.0 - 2.0 * u);
            }
            "crash_zoom" => z = 1.0 + a * 3.0 * (st / 0.35).min(1.0).powi(3),
            "dolly_zoom" => {
                z = 1.0 + a * 1.4 * prog;
                cy += a * 14.0 * k * prog;
            }
            "handheld" => {
                cx += ((st * 1.7).sin() + (st * 3.1).sin() * 0.5) * a * 6.0 * k;
                cy += ((st * 2.3).cos() + (st * 4.3).sin() * 0.5) * a * 6.0 * k;
                z = 1.0 + a * 0.15;
                rot += (st * 1.3).sin() * a * 1.4;
            }
            "tilt_up" | "tilt_down" => {
                z = 1.0 + a;
                let max = h / 2.0 * (1.0 - 1.0 / z);
                let dir = if sc.camera == "tilt_up" { 1.0 } else { -1.0 };
                cy += dir * max * (1.0 - 2.0 * prog);
            }
            "hero_rise" => {
                z = 1.0 + a * 0.8 * prog;
                let max = h / 2.0 * (1.0 - 1.0 / z.max(1.05));
                cy += max * (1.0 - prog);
            }
            "crane_up" => {
                z = 1.0 + a * (1.0 - prog * 0.7);
                cy += (0.5 - prog) * a * 26.0 * k;
            }
            "arc_left" => {
                z = 1.0 + a * 0.45;
                let ang = (prog - 0.5) * 1.2;
                cx += ang.sin() * a * 42.0 * k;
                cy += (1.0 - ang.cos()) * a * 28.0 * k;
            }
            "orbit" => {
                z = 1.0 + a * 0.5;
                let ang = prog * std::f32::consts::TAU * 0.5;
                cx += ang.cos() * a * 20.0 * k - a * 20.0 * k;
                cy += ang.sin() * a * 10.0 * k;
            }
            "shake" => {
                cx += (st * 47.0).sin() * a * 12.0 * k;
                cy += (st * 61.0).cos() * a * 12.0 * k;
                rot += (st * 39.0).sin() * a * 2.0;
            }
            _ => {}
        }
    }
    View { idx, off, st, cx, cy, z, rot }
}

/// Item position (frame pixels, before the camera) including its `to` movement.
pub fn item_pos(sc: &Scene, it: &Item, st: f32, w: f32, h: f32) -> (f32, f32) {
    let (mut x, mut y) = (it.at[0] * w, it.at[1] * h);
    if let (Some(to), false) = (it.to, matches!(it.kind.as_str(), "line" | "arrow")) {
        let e = it.end.unwrap_or(sc.duration);
        let m = smooth((st - it.start) / (e - it.start).max(1e-3));
        x += (to[0] * w - x) * m;
        y += (to[1] * h - y) * m;
    }
    (x, y)
}

pub fn render(p: &Project, t: f32) -> Canvas {
    let (w, h) = (p.video.width.max(1) as f32, p.video.height.max(1) as f32);
    let k = w / 640.0;
    let mut cv = Canvas::new(p.video.width.max(1), p.video.height.max(1));
    if p.scenes.is_empty() {
        return cv;
    }
    let v = view(p, t);
    let (idx, off, st, cx, cy, z) = (v.idx, v.off, v.st, v.cx, v.cy, v.z);
    let sc = &p.scenes[idx];
    let st_style = style_by_id(&p.video.style);

    // Camera coordinate transform with depth parallax
    let tx_d = |x: f32, depth: f32| {
        let pz = (z + depth * 0.08 * (z - 1.0)).max(0.2);
        (x - cx) * pz + w / 2.0
    };
    let ty_d = |y: f32, depth: f32| {
        let pz = (z + depth * 0.08 * (z - 1.0)).max(0.2);
        (y - cy) * pz + h / 2.0
    };
    let tx = |x: f32| tx_d(x, 0.0);
    let ty = |y: f32| ty_d(y, 0.0);

    // Background + radial atmospheric glow fused in one pass
    let (top, bot) = bg_colors(&sc.bg, &p.video.style);
    if p.video.style != "blank" && p.video.style != "pixel" {
        cv.gradient_with_glow(top, bot, tx(sc.light_pos[0] * w), ty(sc.light_pos[1] * h), w.max(h) * 0.68, hex(st_style.glow_col), 0.28);
    } else {
        cv.gradient(top, bot);
    }

    // Optional city skyline silhouette for Dino City / Neon
    if matches!(p.video.style.as_str(), "dino_city" | "neon") {
        let gy = sc.ground.unwrap_or(0.83) * h;
        let b_col = if p.video.style == "neon" { hex("#0c091e") } else { hex("#1b102d") };
        let win_col = if p.video.style == "neon" { hex("#22d3ee") } else { hex("#fbbf24") };
        for b in 0..14 {
            let bx = (b as f32 / 14.0) * w;
            let bw = w / 13.0;
            let bh = (((b * 37 + 11) % 7) as f32 * 0.04 + 0.08) * h;
            let x0 = tx_d(bx, -2.5);
            let x1 = tx_d(bx + bw, -2.5);
            let y0 = ty_d(gy - bh, -2.5);
            let y1 = ty_d(gy, -2.5);
            cv.rect(x0, y0, x1, y1, b_col, 0.92);
            if b % 2 == 0 {
                cv.rect(x0 + 4.0 * k, y0 + 6.0 * k, x0 + 9.0 * k, y0 + 11.0 * k, win_col, 0.45);
            }
        }
    }

    // Ground plane
    if let Some(g) = sc.ground {
        let gcol = if sc.ground_color == "#3a5a3a" && p.video.style != "pixel" && p.video.style != "toon" {
            hex(st_style.ground_col)
        } else {
            hex(&sc.ground_color)
        };
        cv.rect(0.0, ty(g * h), w, h, gcol, 1.0);
        // subtle horizon rim
        cv.line(0.0, ty(g * h), w, ty(g * h), 1.5 * k, lerp_rgb(gcol, [255, 255, 255], 0.14), 0.5);
    }

    // Sort items by depth (far -> near)
    let mut order: Vec<usize> = (0..sc.item.len()).collect();
    order.sort_by(|&a, &b| sc.item[a].depth.total_cmp(&sc.item[b].depth));

    let boil = (st * 8.0).floor();
    let lpx = sc.light_pos[0] * w;
    let lpy = sc.light_pos[1] * h;

    for n in order {
        let it = &sc.item[n];
        if st < it.start || it.end.is_some_and(|e| it.to.is_none() && st >= e) {
            continue;
        }
        let u = ((st - it.start) / it.dur.max(1e-3)).clamp(0.0, 1.0);
        let (mut x, mut y) = item_pos(sc, it, st, w, h);
        let (mut scale, mut alpha) = (1.0f32, it.opacity.clamp(0.0, 1.0));
        let mut angle_deg = it.rotation + v.rot;

        // Entry / legacy anim
        match it.anim.as_str() {
            "pop_in" => scale = out_back(u).max(0.0),
            "fade_in" => alpha *= u,
            "slide_in" => x -= (1.0 - u).powi(3) * 0.25 * w,
            "bounce" => y -= (st * 6.0).sin().abs() * 0.05 * h,
            "wobble" => x += (st * 12.0).sin() * 0.008 * w,
            "walk" => y -= (st * 10.0).sin().abs() * 0.01 * h,
            _ => {}
        }

        // Continuous action
        match it.action.as_str() {
            "sway" => angle_deg += (st * 1.9).sin() * 2.2,
            "head_tilt" => angle_deg += (st * 1.4).sin() * 1.5,
            "float" => y += (st * 2.1).sin() * 0.018 * h,
            "spin" => angle_deg += st * 75.0,
            "jump" => y -= (st * 4.0).sin().max(0.0).powi(2) * 0.09 * h,
            "walk" | "run" => {
                let spd = if it.action == "run" { 14.0 } else { 8.5 };
                y -= (st * spd).sin().abs() * 0.012 * h;
            }
            _ => {}
        }

        // Depth scale
        let depth_scale = (1.0 + it.depth * 0.12).clamp(0.35, 2.2);
        scale *= depth_scale;

        let (mut sx, mut sy) = (tx_d(x, it.depth), ty_d(y, it.depth));
        if p.video.style == "sketch" || st_style.sketch_boil {
            let j = |m: f32| ((boil * 12.9898 + n as f32 * 78.233 + m).sin() * 43758.5).fract() * 1.8 * k;
            sx += j(1.0);
            sy += j(2.0);
        }

        let col = hex(&it.color);
        let hl_bg = hex(&it.highlight_color);
        let hl_fg = hex(&it.highlight_text);
        let cell = it.size * scale * z * k;
        let angle_rad = angle_deg.to_radians();
        let mode = BlendMode::from_str(&it.blend);

        // Lighting response for catch_light
        let light_mul = if it.catch_light {
            let dx = (x - lpx) / w;
            let dy = (y - lpy) / h;
            let dist = (dx * dx + dy * dy).sqrt();
            let fall = (1.0 - dist / sc.light_radius.max(0.25)).clamp(0.0, 1.0) * sc.light_intensity;
            let lc = hex(&sc.light_color);
            [
                (sc.light_ambient + fall * (lc[0] as f32 / 255.0) * 0.75).clamp(0.25, 1.35),
                (sc.light_ambient + fall * (lc[1] as f32 / 255.0) * 0.75).clamp(0.25, 1.35),
                (sc.light_ambient + fall * (lc[2] as f32 / 255.0) * 0.75).clamp(0.25, 1.35),
            ]
        } else {
            [1.0, 1.0, 1.0]
        };

        // Dynamic cast shadow projected away from light_pos
        if it.shadow && it.kind != "text" && it.kind != "line" && it.kind != "arrow" {
            let sdx = ((x - lpx) / w).clamp(-0.6, 0.6);
            let sdy = ((y - lpy) / h).clamp(-0.3, 0.6);
            let sh_x = sx + sdx * 36.0 * k * z;
            let sh_y = if it.kind == "character" {
                sy + 4.0 * k * z
            } else {
                sy + 14.0 * k * z + sdy * 18.0 * k * z
            };
            let rx = (w * 0.09 * scale * z).max(16.0 * k);
            let ry = (h * 0.028 * scale * z).max(6.0 * k);
            cv.ellipse_shadow(sh_x, sh_y, rx, ry, 0.0, [0, 0, 0], alpha * 0.48);
        }

        match it.kind.as_str() {
            "rect" => {
                let rw = it.w * w * scale * z;
                let rh = it.h * h * scale * z;
                if it.frame_style == "polaroid" {
                    draw_polaroid(&mut cv, sx, sy, rw, rh, angle_rad, col, &it.text, alpha, k * z, None);
                } else {
                    let rad = if it.frame_style == "rounded" { (rw.min(rh) * 0.14).max(4.0) } else { 2.0 };
                    if it.shadow {
                        cv.rounded_rect_rot(sx + 6.0 * k, sy + 8.0 * k, rw, rh, angle_rad, rad, [0, 0, 0], alpha * 0.42, BlendMode::Normal);
                    }
                    let lit_col = [
                        (col[0] as f32 * light_mul[0]).min(255.0) as u8,
                        (col[1] as f32 * light_mul[1]).min(255.0) as u8,
                        (col[2] as f32 * light_mul[2]).min(255.0) as u8,
                    ];
                    cv.rounded_rect_rot(sx, sy, rw, rh, angle_rad, rad, lit_col, alpha, mode);
                    if it.frame_style == "taped" {
                        draw_tape(&mut cv, sx, sy, rw, rh, angle_rad, alpha, k * z);
                    }
                }
            }
            "image" => {
                if let Some(img) = load_image(&it.file) {
                    let dw = it.w * w * scale * z;
                    let dh = dw * img.2 as f32 / img.1 as f32;
                    if it.frame_style == "polaroid" {
                        draw_polaroid(&mut cv, sx, sy, dw, dh, angle_rad, col, &it.text, alpha, k * z, Some((&img.0, img.1, img.2, it.mirror, light_mul)));
                    } else {
                        if it.shadow {
                            cv.rounded_rect_rot(sx + 6.0 * k, sy + 9.0 * k, dw, dh, angle_rad, 3.0, [0, 0, 0], alpha * 0.45, BlendMode::Normal);
                        }
                        cv.image_xform(&img.0, img.1, img.2, sx, sy, dw, dh, angle_rad, it.mirror, alpha, light_mul, mode);
                        if it.frame_style == "taped" {
                            draw_tape(&mut cv, sx, sy, dw, dh, angle_rad, alpha, k * z);
                        }
                    }
                }
            }
            "circle" => {
                cv.circle_mode(sx, sy, it.r * w * scale * z, col, alpha, mode);
            }
            "line" | "arrow" => {
                let to = it.to.unwrap_or([it.at[0] + 0.3, it.at[1]]);
                let (ex, ey) = (tx_d(to[0] * w, it.depth), ty_d(to[1] * h, it.depth));
                let segs = 24;
                let (dx, dy) = (ex - sx, ey - sy);
                let len = (dx * dx + dy * dy).sqrt().max(1e-3);
                let (nx, ny) = (-dy / len, dx / len);
                let pt = |i: usize| {
                    let f = i as f32 / segs as f32;
                    let o = (f * 9.0 + st * 8.0).sin() * it.wobble * z * k * (f * (1.0 - f) * 4.0);
                    (sx + dx * f + nx * o, sy + dy * f + ny * o)
                };
                for i in 0..segs {
                    let (a, b) = (pt(i), pt(i + 1));
                    cv.line_mode(a.0, a.1, b.0, b.1, it.thickness * z * k, col, alpha, mode);
                }
                if it.kind == "arrow" {
                    let (ux, uy) = (dx / len, dy / len);
                    let hs = (it.thickness * 3.6 * z * k).max(10.0 * k);
                    let tip = (ex, ey);
                    let p1 = (ex - ux * hs + nx * hs * 0.55, ey - uy * hs + ny * hs * 0.55);
                    let p2 = (ex - ux * hs - nx * hs * 0.55, ey - uy * hs - ny * hs * 0.55);
                    cv.polygon(&[tip, p1, p2], col, alpha, mode);
                }
            }
            "pie_chart" => {
                let rad = (it.r * w * scale * z).max(12.0);
                let sweep = smooth(u) * std::f32::consts::TAU;
                let slices = [
                    (0.52, col),
                    (0.28, hl_bg),
                    (0.20, hex("#fbbf24")),
                ];
                let mut a0 = -std::f32::consts::FRAC_PI_2 + angle_rad;
                for (frac, scol) in slices {
                    let span = frac * sweep;
                    if span > 0.01 {
                        cv.pie_wedge(sx, sy, rad, a0, a0 + span, scol, alpha);
                    }
                    a0 += span;
                }
                cv.ring(sx, sy, rad, 2.2 * k * z, [255, 255, 255], alpha * 0.5);
            }
            "bar_chart" => {
                let bw = it.w * w * scale * z;
                let bh = it.h * h * scale * z;
                let grow = smooth(u);
                let vals = [0.28f32, 0.42, 0.55, 0.76, 0.96];
                let n_bars = vals.len() as f32;
                let gap = bw * 0.08;
                let single_w = (bw - gap * (n_bars + 1.0)) / n_bars;
                let x_start = sx - bw * 0.5 + gap;
                let y_base = sy + bh * 0.5;
                cv.line(sx - bw * 0.5, y_base, sx + bw * 0.5, y_base, 2.2 * k * z, [220, 220, 220], alpha * 0.7);
                for (bi, &val) in vals.iter().enumerate() {
                    let h_bar = val * bh * grow;
                    let bx = x_start + bi as f32 * (single_w + gap) + single_w * 0.5;
                    let bcol = if bi == vals.len() - 1 { hex("#fbbf24") } else { col };
                    cv.rounded_rect_rot(bx, y_base - h_bar * 0.5, single_w, h_bar.max(2.0), 0.0, 3.0 * k, bcol, alpha, mode);
                }
            }
            "magnifying_glass" => {
                let rad = (it.r * w * scale * z).max(12.0);
                // Handle
                let hx0 = sx + rad * 0.70;
                let hy0 = sy + rad * 0.70;
                let hx1 = sx + rad * 1.65;
                let hy1 = sy + rad * 1.65;
                cv.line(hx0, hy0, hx1, hy1, (rad * 0.24).max(4.0), col, alpha);
                cv.magnify_circle(sx, sy, rad, 1.85, col, alpha);
            }
            "character" => {
                draw_character(&mut cv, it, sx, sy, scale * z * k, st, angle_rad, light_mul, alpha, &p.video.style);
            }
            "text" => {
                let fkind = FontKind::from_str(&it.font);
                if fkind == FontKind::Pixel || p.video.style == "pixel" {
                    draw_pixel_text(&mut cv, it, sx, sy, cell, w, u, col, alpha);
                } else {
                    let px = (it.size * 3.8 * scale * z * k).max(8.0);
                    let max_w = w * 0.90;
                    let total_words = it.text.split_whitespace().count().max(1);
                    let word_limit = if it.anim == "typewriter" {
                        ((total_words as f32 * u).ceil() as usize).max(1)
                    } else {
                        usize::MAX
                    };
                    let glow = p.video.style == "neon" || p.video.style == "ember";
                    cv.draw_rich_text(&it.text, sx, sy, px, max_w, fkind, col, hl_bg, hl_fg, alpha, word_limit, it.shadow, glow, angle_rad);
                }
            }
            "sprite" => {
                let art: Vec<&str> = if it.art.is_empty() {
                    sprite(&it.sprite).map(|a| a.to_vec()).unwrap_or_default()
                } else {
                    it.art.iter().map(|s| s.as_str()).collect()
                };
                let aw = art.iter().map(|r| r.chars().count()).max().unwrap_or(0) as f32;
                let (ox, oy) = (sx - aw * cell / 2.0, sy - art.len() as f32 * cell);
                for (ry, row) in art.iter().enumerate() {
                    for (rx, ch) in row.chars().enumerate() {
                        let rx_eff = if it.mirror { (aw as usize).saturating_sub(1 + rx) } else { rx };
                        let c = if let Some(v) = it.palette.get(&ch.to_string()) {
                            hex(v)
                        } else if ch == 'c' {
                            col
                        } else if let Some(v) = palette_char(ch) {
                            v
                        } else {
                            continue;
                        };
                        let c = [
                            (c[0] as f32 * light_mul[0]).min(255.0) as u8,
                            (c[1] as f32 * light_mul[1]).min(255.0) as u8,
                            (c[2] as f32 * light_mul[2]).min(255.0) as u8,
                        ];
                        let (px, py) = (ox + rx_eff as f32 * cell, oy + ry as f32 * cell);
                        cv.rect(px, py, px + cell, py + cell, c, alpha);
                    }
                }
            }
            _ => {}
        }
    }

    // Fused single-pass interactive scene lighting + vignette + film grain
    let do_light = p.video.style != "blank" && p.video.style != "pixel";
    if !do_light {
        match sc.light.as_str() {
            "sunset" => cv.tint([1.0, 0.75, 0.55], 0.5),
            "night" => cv.tint([0.4, 0.5, 0.9], 0.6),
            "neon" => cv.tint([1.0, 0.5, 1.0], 0.4),
            "morning" => cv.tint([1.0, 0.95, 0.8], 0.35),
            "fire" => cv.tint([1.0, 0.55, 0.3], 0.5),
            "moonlight" => cv.tint([0.6, 0.7, 1.0], 0.4),
            _ => {}
        }
    }
    cv.post_light_vignette_grain(
        do_light,
        sc.light_pos[0],
        sc.light_pos[1],
        sc.light_radius,
        hex(&sc.light_color),
        sc.light_intensity,
        sc.light_ambient,
        &sc.light_pattern,
        st,
        st_style.vignette,
        st_style.grain,
    );

    // Art style post-processing
    if st_style.bloom > 0.01 {
        cv.bloom(160, st_style.bloom);
    }
    if st_style.pixel_block > 1 {
        cv.pixelate(st_style.pixel_block * (k.ceil() as usize).max(1));
    }
    if p.video.style == "crt" || st_style.crt {
        cv.crt();
    }

    // Transitions in
    if sc.transition == "fade" && st < 0.4 {
        cv.tint([0.0; 3], 1.0 - st / 0.4);
    } else if sc.transition == "crossfade" && idx > 0 && st < 0.5 {
        let prev = render(p, off - 1e-3);
        cv.mix(&prev, 1.0 - st / 0.5);
    } else if sc.transition == "wipe_left" && idx > 0 && st < 0.45 {
        let prev = render(p, off - 1e-3);
        let split = ((st / 0.45) * cv.w as f32) as usize;
        for y in 0..cv.h {
            for x in split..cv.w {
                let i = (y * cv.w + x) * 4;
                cv.px[i..i + 4].copy_from_slice(&prev.px[i..i + 4]);
            }
        }
    } else if sc.transition == "zoom_in" && idx > 0 && st < 0.4 {
        let prev = render(p, off - 1e-3);
        cv.mix(&prev, (1.0 - st / 0.4).powi(2));
    }
    cv
}

fn draw_pixel_text(cv: &mut Canvas, it: &Item, sx: f32, sy: f32, cell: f32, w: f32, u: f32, col: Rgb, alpha: f32) {
    let per_line = ((0.9 * w / (6.0 * cell.max(1.0))).floor() as usize).max(1);
    let mut lines: Vec<Vec<char>> = vec![];
    for word in it.text.split_whitespace() {
        let wl = word.chars().count();
        match lines.last_mut() {
            Some(l) if l.len() + 1 + wl <= per_line => {
                l.push(' ');
                l.extend(word.chars());
            }
            _ => lines.push(word.chars().collect()),
        }
    }
    let all: usize = lines.iter().map(|l| l.len()).sum();
    let mut left = if it.anim == "typewriter" { (all as f32 * u).ceil() as usize } else { usize::MAX };
    let block_h = lines.len() as f32 * 8.0 * cell;
    for (li, line) in lines.iter().enumerate() {
        let total = (line.len() as f32 * 6.0 - 1.0) * cell;
        let ly = sy - block_h / 2.0 + li as f32 * 8.0 * cell + 0.5 * cell;
        for (i, ch) in line.iter().enumerate() {
            if left == 0 {
                break;
            }
            left -= 1;
            let up = ch.to_ascii_uppercase();
            let Some((_, rows)) = FONT.iter().find(|(c, _)| *c == up) else { continue };
            let gx = sx - total / 2.0 + i as f32 * 6.0 * cell;
            for (ry, row) in rows.iter().enumerate() {
                for cx_ in 0..5 {
                    if row >> (4 - cx_) & 1 == 1 {
                        let (px, py) = (gx + cx_ as f32 * cell, ly + ry as f32 * cell);
                        cv.rect(px, py, px + cell, py + cell, col, alpha);
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_polaroid(
    cv: &mut Canvas,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    angle: f32,
    inner_col: Rgb,
    caption: &str,
    alpha: f32,
    k: f32,
    img: Option<(&[u8], usize, usize, bool, [f32; 3])>,
) {
    let pad = (w.min(h) * 0.08).max(5.0 * k);
    let bot_pad = (w.min(h) * 0.22).max(14.0 * k);
    let fw = w + pad * 2.0;
    let fh = h + pad + bot_pad;
    let (s, c) = angle.sin_cos();
    let img_cx = cx + (bot_pad - pad) * 0.5 * s;
    let img_cy = cy - (bot_pad - pad) * 0.5 * c;

    cv.rounded_rect_rot(cx + 7.0 * k, cy + 9.0 * k, fw, fh, angle, 3.0 * k, [0, 0, 0], alpha * 0.45, BlendMode::Normal);
    cv.rounded_rect_rot(cx, cy, fw, fh, angle, 3.0 * k, [246, 244, 238], alpha, BlendMode::Normal);

    if let Some((src, sw, sh, mirror, lmul)) = img {
        cv.image_xform(src, sw, sh, img_cx, img_cy, w, h, angle, mirror, alpha, lmul, BlendMode::Normal);
    } else {
        // Stylized architectural night casino facade inside Polaroid
        cv.rounded_rect_rot(img_cx, img_cy, w, h, angle, 2.0, [14, 18, 28], alpha, BlendMode::Normal);
        let roof = (img_cx - w * 0.36 * s, img_cy + w * 0.36 * c);
        let b_cx = img_cx + h * 0.08 * s;
        let b_cy = img_cy - h * 0.08 * c;
        let _ = roof;
        cv.rounded_rect_rot(b_cx, b_cy, w * 0.78, h * 0.68, angle, 2.0, inner_col, alpha, BlendMode::Normal);
        // Warm glowing marquee strip
        let m_cx = img_cx + h * 0.22 * s;
        let m_cy = img_cy - h * 0.22 * c;
        cv.rounded_rect_rot(m_cx, m_cy, w * 0.62, h * 0.08, angle, 1.0, [251, 191, 36], alpha * 0.9, BlendMode::Normal);
        // Lit facade windows
        for row in 0..3 {
            for col_i in 0..5 {
                let lx = (col_i as f32 - 2.0) * w * 0.13;
                let ly = (row as f32 - 0.5) * h * 0.15;
                let wx = img_cx + lx * c - ly * s;
                let wy = img_cy + lx * s + ly * c;
                let lit = (row * 3 + col_i) % 2 == 0;
                let wcol = if lit { [253, 224, 118] } else { [38, 48, 68] };
                cv.rounded_rect_rot(wx, wy, w * 0.08, h * 0.09, angle, 1.0, wcol, alpha * 0.92, BlendMode::Normal);
            }
        }
        // Subtle dark foreground street reflection
        let st_cx = img_cx - h * 0.34 * s;
        let st_cy = img_cy + h * 0.34 * c;
        cv.rounded_rect_rot(st_cx, st_cy, w * 0.96, h * 0.20, angle, 1.0, [10, 12, 18], alpha * 0.9, BlendMode::Normal);
    }

    if !caption.trim().is_empty() {
        let cap_y_off = fh * 0.5 - bot_pad * 0.5;
        let tcx = cx - cap_y_off * s;
        let tcy = cy + cap_y_off * c;
        cv.draw_rich_text(caption, tcx, tcy, (bot_pad * 0.48).max(9.0), w, FontKind::Serif, [26, 26, 30], [251, 191, 36], [20, 20, 20], alpha, usize::MAX, false, false, angle);
    }
}

fn draw_tape(cv: &mut Canvas, cx: f32, cy: f32, w: f32, h: f32, angle: f32, alpha: f32, k: f32) {
    let (s, c) = angle.sin_cos();
    for side in [-1.0f32, 1.0] {
        let lx = side * w * 0.36;
        let ly = -h * 0.48;
        let tx = cx + lx * c - ly * s;
        let ty = cy + lx * s + ly * c;
        cv.rounded_rect_rot(tx, ty, 32.0 * k, 12.0 * k, angle - side * 0.45, 1.5, [238, 225, 185], alpha * 0.72, BlendMode::Normal);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_character(cv: &mut Canvas, it: &Item, bx: f32, by: f32, sc: f32, st: f32, angle: f32, lmul: [f32; 3], alpha: f32, style_id: &str) {
    let flip = if it.mirror { -1.0 } else { 1.0 };
    let is_sil = it.sprite == "silhouette" || style_id == "shadow";
    let base = hex(&it.color);
    let pcol = |key: &str, default: Rgb| -> Rgb {
        it.palette.get(key).map_or(default, |s| hex(s))
    };
    let pstr = |key: &str, default: &str| -> String {
        it.palette.get(key).cloned().unwrap_or_else(|| default.to_string())
    };
    let pf32 = |key: &str, default: f32| -> f32 {
        it.palette.get(key).and_then(|s| s.parse::<f32>().ok()).unwrap_or(default)
    };

    let mul = |c: Rgb| -> Rgb {
        if is_sil {
            [12, 14, 18]
        } else {
            [
                (c[0] as f32 * lmul[0]).min(255.0) as u8,
                (c[1] as f32 * lmul[1]).min(255.0) as u8,
                (c[2] as f32 * lmul[2]).min(255.0) as u8,
            ]
        }
    };

    let suit = mul(base);
    let shirt = mul(pcol("shirt", [238, 240, 245]));
    let skin = mul(pcol("skin", [236, 194, 156]));
    let hair = mul(pcol("hair", [36, 28, 24]));
    let tie = mul(pcol("tie", [220, 38, 38]));
    let pants = mul(pcol("pants", lerp_rgb(base, [10, 12, 18], 0.45)));
    let hat_col = mul(pcol("hat", [24, 24, 28]));
    let shoe_col = mul(pcol("shoes", [18, 18, 22]));

    let head_sc = pf32("head_scale", 1.0).clamp(0.65, 1.6);
    let body_w = pf32("body_width", 1.0).clamp(0.7, 1.5);
    let hair_style = pstr("hair_style", "short");
    let hat_style = pstr("hat_style", if it.sprite == "detective" { "fedora" } else { "none" });
    let eyewear = pstr("eyewear", if it.sprite == "dino_director" { "shades" } else { "none" });

    let u = 96.0 * sc;
    let h_tot = u * 1.6;
    let walk_cyc = if matches!(it.action.as_str(), "walk" | "run") {
        (st * if it.action == "run" { 14.0 } else { 8.0 }).sin()
    } else {
        0.0
    };
    let head_tilt = match it.action.as_str() {
        "head_tilt" => (st * 1.8).sin() * 0.14,
        "slump" => 0.18,
        _ => (st * 1.1).sin() * 0.03,
    };
    let (sa, ca) = angle.sin_cos();
    let pt = |lx: f32, ly: f32| -> (f32, f32) {
        let rx = lx * flip;
        (bx + rx * ca - ly * sa, by + rx * sa + ly * ca)
    };

    if it.sprite == "dino_director" {
        let g = mul(if it.color == "#ffffff" || it.color == "#fbbf24" { [251, 191, 36] } else { base });
        let g_dark = mul(pcol("pants", lerp_rgb(g, [180, 90, 0], 0.45)));
        let (tx, ty) = pt(0.0, -h_tot * 0.42);
        cv.rounded_rect_rot(tx, ty, u * 0.56 * body_w, u * 0.72, angle, u * 0.22, g, alpha, BlendMode::Normal);
        let (hx, hy) = pt(u * 0.08, -h_tot * 0.78);
        cv.rounded_rect_rot(hx, hy, u * 0.60 * head_sc, u * 0.38 * head_sc, angle + head_tilt, u * 0.14, g, alpha, BlendMode::Normal);
        if eyewear != "none" {
            let (gx, gy) = pt(u * 0.14, -h_tot * 0.80);
            cv.rounded_rect_rot(gx, gy, u * 0.42 * head_sc, u * 0.12 * head_sc, angle + head_tilt, u * 0.03, [15, 15, 20], alpha, BlendMode::Normal);
        }
        let (lx1, ly1) = pt(-u * 0.14, -h_tot * 0.10);
        let (lx2, ly2) = pt(u * 0.14, -h_tot * 0.10);
        cv.rounded_rect_rot(lx1, ly1, u * 0.16, u * 0.28, angle, 4.0, g_dark, alpha, BlendMode::Normal);
        cv.rounded_rect_rot(lx2, ly2, u * 0.16, u * 0.28, angle, 4.0, g_dark, alpha, BlendMode::Normal);
        let (cx, cy) = pt(u * 0.34 * body_w, -h_tot * 0.44);
        cv.rounded_rect_rot(cx, cy, u * 0.36, u * 0.28, angle - 0.15, 2.0, [24, 24, 28], alpha, BlendMode::Normal);
        cv.rounded_rect_rot(cx, cy - u * 0.14, u * 0.36, u * 0.07, angle - 0.15, 1.0, tie, alpha, BlendMode::Normal);
        return;
    }

    // Tapered trousers & shoes
    let leg_h = h_tot * 0.41;
    let l1_x = -u * 0.085 * body_w + walk_cyc * u * 0.09;
    let l2_x = u * 0.085 * body_w - walk_cyc * u * 0.09;
    let l1 = pt(l1_x, -leg_h * 0.5);
    let l2 = pt(l2_x, -leg_h * 0.5);
    cv.rounded_rect_rot(l1.0, l1.1, u * 0.115 * body_w, leg_h, angle + walk_cyc * 0.16, u * 0.04, pants, alpha, BlendMode::Normal);
    cv.rounded_rect_rot(l2.0, l2.1, u * 0.115 * body_w, leg_h, angle - walk_cyc * 0.16, u * 0.04, pants, alpha, BlendMode::Normal);
    let s1 = pt(l1_x - u * 0.015, -u * 0.025);
    let s2 = pt(l2_x + u * 0.015, -u * 0.025);
    cv.rounded_rect_rot(s1.0, s1.1, u * 0.14, u * 0.055, angle, u * 0.02, shoe_col, alpha, BlendMode::Normal);
    cv.rounded_rect_rot(s2.0, s2.1, u * 0.14, u * 0.055, angle, u * 0.02, shoe_col, alpha, BlendMode::Normal);

    // Sculpted suit jacket polygon
    let slump_y = if it.action == "slump" { u * 0.08 } else { 0.0 };
    let jacket_pts = [
        pt(-u * 0.21 * body_w, -h_tot * 0.72 + slump_y),
        pt(u * 0.21 * body_w, -h_tot * 0.72 + slump_y),
        pt(u * 0.16 * body_w, -h_tot * 0.40 + slump_y),
        pt(-u * 0.16 * body_w, -h_tot * 0.40 + slump_y),
    ];
    cv.polygon(&jacket_pts, suit, alpha, BlendMode::Normal);
    let sh_l = pt(-u * 0.18 * body_w, -h_tot * 0.70 + slump_y);
    let sh_r = pt(u * 0.18 * body_w, -h_tot * 0.70 + slump_y);
    cv.circle(sh_l.0, sh_l.1, u * 0.055, suit, alpha);
    cv.circle(sh_r.0, sh_r.1, u * 0.055, suit, alpha);

    if it.sprite == "executive" || it.sprite == "detective" || it.palette.contains_key("tie") {
        let v_shirt = [
            pt(-u * 0.065, -h_tot * 0.73 + slump_y),
            pt(u * 0.065, -h_tot * 0.73 + slump_y),
            pt(0.0, -h_tot * 0.54 + slump_y),
        ];
        cv.polygon(&v_shirt, shirt, alpha, BlendMode::Normal);
        let tie_pts = [
            pt(-u * 0.018, -h_tot * 0.71 + slump_y),
            pt(u * 0.018, -h_tot * 0.71 + slump_y),
            pt(u * 0.025, -h_tot * 0.58 + slump_y),
            pt(0.0, -h_tot * 0.53 + slump_y),
            pt(-u * 0.025, -h_tot * 0.58 + slump_y),
        ];
        cv.polygon(&tie_pts, tie, alpha, BlendMode::Normal);
    }

    // Arms + hands
    let arm_wave = match it.action.as_str() {
        "wave" => (st * 6.0).sin() * 0.45 - 1.2,
        "victory" => -2.2,
        "point" => -0.9,
        _ => -walk_cyc * 0.22,
    };
    let arm_l = pt(-u * 0.22 * body_w, -h_tot * 0.56 + slump_y);
    let arm_r = pt(u * 0.22 * body_w, -h_tot * 0.56 + slump_y);
    let sleeve = mul(lerp_rgb(base, [0, 0, 0], 0.12));
    cv.rounded_rect_rot(arm_l.0, arm_l.1, u * 0.088, h_tot * 0.28, angle + walk_cyc * 0.20, u * 0.038, sleeve, alpha, BlendMode::Normal);
    cv.rounded_rect_rot(arm_r.0, arm_r.1, u * 0.088, h_tot * 0.28, angle + arm_wave, u * 0.038, sleeve, alpha, BlendMode::Normal);
    let hand_l = pt(-u * 0.23 * body_w, -h_tot * 0.41 + slump_y);
    let hand_r = pt(u * 0.23 * body_w, -h_tot * 0.41 + slump_y);
    cv.circle(hand_l.0, hand_l.1, u * 0.038, skin, alpha);
    cv.circle(hand_r.0, hand_r.1, u * 0.038, skin, alpha);

    // Neck + head + customizable hair, hat & eyewear
    let neck = pt(0.0, -h_tot * 0.75 + slump_y);
    cv.rounded_rect_rot(neck.0, neck.1, u * 0.085, u * 0.10, angle, 2.0, mul(lerp_rgb(pcol("skin", [236, 194, 156]), [0, 0, 0], 0.12)), alpha, BlendMode::Normal);
    let head_r = u * 0.135 * head_sc;
    let head = pt(0.0, -h_tot * 0.855 + slump_y);
    cv.circle(head.0, head.1, head_r, skin, alpha);

    match hair_style.as_str() {
        "bald" => {}
        "tall" => {
            let hp = pt(0.0, -h_tot * 0.935 + slump_y);
            cv.rounded_rect_rot(hp.0, hp.1, u * 0.28 * head_sc, u * 0.17 * head_sc, angle + head_tilt, u * 0.06, hair, alpha, BlendMode::Normal);
        }
        "spiky" => {
            for dx in [-0.09, 0.0, 0.09] {
                let sp = [
                    pt(u * (dx - 0.05) * head_sc, -h_tot * 0.90 + slump_y),
                    pt(u * dx * head_sc, -h_tot * 1.01 + slump_y),
                    pt(u * (dx + 0.05) * head_sc, -h_tot * 0.90 + slump_y),
                ];
                cv.polygon(&sp, hair, alpha, BlendMode::Normal);
            }
        }
        _ => {
            let hp = pt(0.0, -h_tot * 0.915 + slump_y);
            cv.rounded_rect_rot(hp.0, hp.1, u * 0.26 * head_sc, u * 0.11 * head_sc, angle + head_tilt, u * 0.055, hair, alpha, BlendMode::Normal);
        }
    }

    match hat_style.as_str() {
        "fedora" => {
            let brim = pt(0.0, -h_tot * 0.92 + slump_y);
            cv.rounded_rect_rot(brim.0, brim.1, u * 0.42 * head_sc, u * 0.048, angle + head_tilt, 2.0, hat_col, alpha, BlendMode::Normal);
            let crown = pt(0.0, -h_tot * 0.97 + slump_y);
            cv.rounded_rect_rot(crown.0, crown.1, u * 0.25 * head_sc, u * 0.11 * head_sc, angle + head_tilt, 3.0, hat_col, alpha, BlendMode::Normal);
        }
        "cap" => {
            let dome = pt(0.0, -h_tot * 0.93 + slump_y);
            cv.rounded_rect_rot(dome.0, dome.1, u * 0.27 * head_sc, u * 0.11 * head_sc, angle + head_tilt, 6.0, hat_col, alpha, BlendMode::Normal);
            let visor = pt(u * 0.12 * head_sc, -h_tot * 0.905 + slump_y);
            cv.rounded_rect_rot(visor.0, visor.1, u * 0.22 * head_sc, u * 0.038, angle + head_tilt, 2.0, hat_col, alpha, BlendMode::Normal);
        }
        "crown" => {
            let cr = [
                pt(-u * 0.11 * head_sc, -h_tot * 0.93 + slump_y),
                pt(-u * 0.11 * head_sc, -h_tot * 1.01 + slump_y),
                pt(-u * 0.04 * head_sc, -h_tot * 0.96 + slump_y),
                pt(0.0, -h_tot * 1.03 + slump_y),
                pt(u * 0.04 * head_sc, -h_tot * 0.96 + slump_y),
                pt(u * 0.11 * head_sc, -h_tot * 1.01 + slump_y),
                pt(u * 0.11 * head_sc, -h_tot * 0.93 + slump_y),
            ];
            cv.polygon(&cr, mul([251, 191, 36]), alpha, BlendMode::Normal);
        }
        _ => {}
    }

    if !is_sil {
        let e1 = pt(-u * 0.045 * head_sc, -h_tot * 0.855 + slump_y);
        let e2 = pt(u * 0.045 * head_sc, -h_tot * 0.855 + slump_y);
        match eyewear.as_str() {
            "shades" => {
                cv.rounded_rect_rot(e1.0, e1.1, u * 0.08 * head_sc, u * 0.045 * head_sc, angle + head_tilt, 2.0, [14, 14, 18], alpha, BlendMode::Normal);
                cv.rounded_rect_rot(e2.0, e2.1, u * 0.08 * head_sc, u * 0.045 * head_sc, angle + head_tilt, 2.0, [14, 14, 18], alpha, BlendMode::Normal);
                let br = pt(0.0, -h_tot * 0.855 + slump_y);
                cv.rounded_rect_rot(br.0, br.1, u * 0.04 * head_sc, u * 0.015, angle + head_tilt, 0.5, [14, 14, 18], alpha, BlendMode::Normal);
            }
            "glasses" => {
                cv.ring(e1.0, e1.1, u * 0.036 * head_sc, 2.0, [30, 30, 38], alpha);
                cv.ring(e2.0, e2.1, u * 0.036 * head_sc, 2.0, [30, 30, 38], alpha);
            }
            _ => {
                cv.circle(e1.0, e1.1, (u * 0.016).max(1.2), [22, 22, 26], alpha);
                cv.circle(e2.0, e2.1, (u * 0.016).max(1.2), [22, 22, 26], alpha);
            }
        }
    }
}

type Img = (Vec<u8>, usize, usize);

/// Decoded RGBA images, cached by path (failed loads are cached too).
fn load_image(path: &str) -> Option<Arc<Img>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Img>>>>> = OnceLock::new();
    let mut c = CACHE.get_or_init(Default::default).lock().ok()?;
    c.entry(path.to_string())
        .or_insert_with(|| {
            let i = image::open(path).ok()?.to_rgba8();
            let (w, h) = (i.width() as usize, i.height() as usize);
            Some(Arc::new((i.into_raw(), w, h)))
        })
        .clone()
}
