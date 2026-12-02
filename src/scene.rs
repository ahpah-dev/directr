//! Project model and per-frame renderer.
use crate::canvas::{hex, Canvas, Rgb};
use crate::data::{palette_char, sprite, FONT};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Video {
    pub width: usize,
    pub height: usize,
    pub fps: u32,
    pub style: String, // pixel | sketch | crt
}
impl Default for Video {
    fn default() -> Self {
        Video { width: 640, height: 360, fps: 24, style: "pixel".into() }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    pub file: String, // 16-bit/float WAV
    pub start: f32,
    pub volume: f32,
}
impl Default for Audio {
    fn default() -> Self {
        Audio { file: String::new(), start: 0.0, volume: 1.0 }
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
pub struct Scene {
    pub duration: f32,
    pub bg: Option<Bg>,
    pub ground: Option<f32>,
    pub ground_color: String,
    pub light: String,      // day | sunset | night | neon
    pub camera: String,     // static | push_in | pull_out | pan_left | pan_right | shake
    pub camera_amount: f32,
    pub transition: String, // cut | fade
    pub item: Vec<Item>,
}
impl Default for Scene {
    fn default() -> Self {
        Scene {
            duration: 3.0,
            bg: None,
            ground: None,
            ground_color: "#3a5a3a".into(),
            light: "day".into(),
            camera: "static".into(),
            camera_amount: 0.3,
            transition: "cut".into(),
            item: vec![],
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub kind: String, // text | sprite | rect | circle | line
    pub at: [f32; 2],
    pub to: Option<[f32; 2]>, // movement target (line: end point)
    pub text: String,
    pub sprite: String,
    pub file: String, // image path (kind = "image")
    pub art: Vec<String>,
    pub palette: HashMap<String, String>,
    pub color: String,
    pub size: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub thickness: f32,
    pub anim: String, // none | pop_in | fade_in | slide_in | bounce | wobble | walk
    pub start: f32,
    pub end: Option<f32>,
    pub dur: f32,
    pub wobble: f32,
}
impl Default for Item {
    fn default() -> Self {
        Item {
            kind: String::new(),
            at: [0.5, 0.5],
            to: None,
            text: String::new(),
            sprite: String::new(),
            file: String::new(),
            art: vec![],
            palette: HashMap::new(),
            color: "#ffffff".into(),
            size: 6.0,
            w: 0.2,
            h: 0.2,
            r: 0.05,
            thickness: 3.0,
            anim: "none".into(),
            start: 0.0,
            end: None,
            dur: 0.5,
            wobble: 0.0,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default)]
    pub video: Video,
    #[serde(rename = "scene")]
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub audio: Vec<Audio>,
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

fn bg_colors(b: &Option<Bg>) -> (Rgb, Rgb) {
    let named = |n: &str| -> (Rgb, Rgb) {
        match n {
            "day" => (hex("#6ec6ff"), hex("#d8f1ff")),
            "sunset" => (hex("#3b1f5c"), hex("#ff9a5a")),
            "night" => (hex("#05061a"), hex("#1b2a55")),
            "paper" => (hex("#f4ecd8"), hex("#e8dcc0")),
            _ => (hex("#000000"), hex("#000000")),
        }
    };
    match b {
        None => named("day"),
        Some(Bg::Two([a, b])) => (hex(a), hex(b)),
        Some(Bg::One(s)) if s.starts_with('#') => (hex(s), hex(s)),
        Some(Bg::One(s)) => named(s),
    }
}

/// Which scene is on screen at time `t`, and where its camera is.
pub struct View {
    pub idx: usize,
    pub off: f32, // scene start time
    pub st: f32,  // time inside the scene
    pub cx: f32,
    pub cy: f32,
    pub z: f32,
}

pub fn view(p: &Project, t: f32) -> View {
    let (w, h) = (p.video.width as f32, p.video.height as f32);
    let k = w / 640.0; // sizes in the file are authored for a 640-wide frame
    let mut off = 0.0;
    let mut idx = p.scenes.len() - 1;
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

    // camera: center (cx,cy) and zoom z
    let a = sc.camera_amount;
    let (mut cx, mut cy, mut z) = (w / 2.0, h / 2.0, 1.0f32);
    match sc.camera.as_str() {
        "push_in" => z = 1.0 + a * prog,
        "pull_out" => z = 1.0 + a - a * prog,
        "pan_left" | "pan_right" => {
            z = 1.0 + a;
            let max = w / 2.0 * (1.0 - 1.0 / z);
            let dir = if sc.camera == "pan_left" { 1.0 } else { -1.0 };
            cx += dir * max * (1.0 - 2.0 * prog);
        }
        "crash_zoom" => z = 1.0 + a * 3.0 * (st / 0.35).min(1.0).powi(3),
        "handheld" => {
            cx += ((st * 1.7).sin() + (st * 3.1).sin() * 0.5) * a * 6.0 * k;
            cy += ((st * 2.3).cos() + (st * 4.3).sin() * 0.5) * a * 6.0 * k;
            z = 1.0 + a * 0.15;
        }
        "tilt_up" | "tilt_down" => {
            z = 1.0 + a;
            let max = h / 2.0 * (1.0 - 1.0 / z);
            let dir = if sc.camera == "tilt_up" { 1.0 } else { -1.0 };
            cy += dir * max * (1.0 - 2.0 * prog);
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
        }
        _ => {}
    }
    View { idx, off, st, cx, cy, z }
}

/// Item position (frame pixels, before the camera) including its `to` movement.
pub fn item_pos(sc: &Scene, it: &Item, st: f32, w: f32, h: f32) -> (f32, f32) {
    let (mut x, mut y) = (it.at[0] * w, it.at[1] * h);
    if let (Some(to), true) = (it.to, it.kind != "line") {
        let e = it.end.unwrap_or(sc.duration);
        let m = smooth((st - it.start) / (e - it.start).max(1e-3));
        x += (to[0] * w - x) * m;
        y += (to[1] * h - y) * m;
    }
    (x, y)
}

pub fn render(p: &Project, t: f32) -> Canvas {
    let (w, h) = (p.video.width as f32, p.video.height as f32);
    let k = w / 640.0; // sizes in the file are authored for a 640-wide frame
    let mut cv = Canvas::new(p.video.width, p.video.height);
    let v = view(p, t);
    let (idx, off, st, cx, cy, z) = (v.idx, v.off, v.st, v.cx, v.cy, v.z);
    let sc = &p.scenes[idx];
    let tx = |x: f32| (x - cx) * z + w / 2.0;
    let ty = |y: f32| (y - cy) * z + h / 2.0;

    let (top, bot) = bg_colors(&sc.bg);
    cv.gradient(top, bot);
    if let Some(g) = sc.ground {
        cv.rect(0.0, ty(g * h), w, h, hex(&sc.ground_color), 1.0);
    }

    let boil = (st * 8.0).floor();
    for (n, it) in sc.item.iter().enumerate() {
        if st < it.start || it.end.is_some_and(|e| it.to.is_none() && st >= e) {
            continue;
        }
        let u = ((st - it.start) / it.dur.max(1e-3)).clamp(0.0, 1.0);
        let (mut x, mut y) = item_pos(sc, it, st, w, h);
        let (mut scale, mut alpha) = (1.0f32, 1.0f32);
        match it.anim.as_str() {
            "pop_in" => scale = out_back(u).max(0.0),
            "fade_in" => alpha = u,
            "slide_in" => x -= (1.0 - u).powi(3) * 0.3 * w,
            "bounce" => y -= (st * 6.0).sin().abs() * 0.05 * h,
            "wobble" => x += (st * 12.0).sin() * 0.008 * w,
            "walk" => y -= (st * 10.0).sin().abs() * 0.01 * h,
            _ => {}
        }
        let (mut sx, mut sy) = (tx(x), ty(y));
        if p.video.style == "sketch" {
            // hand-drawn "boil": re-jitter 8 times a second
            let j = |m: f32| ((boil * 12.9898 + n as f32 * 78.233 + m).sin() * 43758.5).fract() * 2.0 * k;
            sx += j(1.0);
            sy += j(2.0);
        }
        let col = hex(&it.color);
        let cell = it.size * scale * z * k;
        match it.kind.as_str() {
            "rect" => {
                let (hw, hh) = (it.w * w * scale * z / 2.0, it.h * h * scale * z / 2.0);
                cv.rect(sx - hw, sy - hh, sx + hw, sy + hh, col, alpha);
            }
            "image" => {
                if let Some(img) = load_image(&it.file) {
                    let dw = it.w * w * scale * z;
                    cv.image(&img.0, img.1, img.2, sx, sy, dw, dw * img.2 as f32 / img.1 as f32, alpha);
                }
            }
            "circle" => cv.circle(sx, sy, it.r * w * scale * z, col, alpha),
            "line" => {
                let to = it.to.unwrap_or(it.at);
                let (ex, ey) = (tx(to[0] * w), ty(to[1] * h));
                let n = 24;
                let (dx, dy) = (ex - sx, ey - sy);
                let len = (dx * dx + dy * dy).sqrt().max(1e-3);
                let (nx, ny) = (-dy / len, dx / len);
                let pt = |i: usize| {
                    let f = i as f32 / n as f32;
                    let o = (f * 9.0 + st * 8.0).sin() * it.wobble * z * k * (f * (1.0 - f) * 4.0);
                    (sx + dx * f + nx * o, sy + dy * f + ny * o)
                };
                for i in 0..n {
                    let (a, b) = (pt(i), pt(i + 1));
                    cv.line(a.0, a.1, b.0, b.1, it.thickness * z * k, col, alpha);
                }
            }
            "text" => {
                // word-wrap to 90% of the frame width at the unzoomed size
                let per_line = ((0.9 * w / (6.0 * it.size * scale * k)).floor() as usize).max(1);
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
                        let c = if let Some(v) = it.palette.get(&ch.to_string()) {
                            hex(v)
                        } else if ch == 'c' {
                            col
                        } else if let Some(v) = palette_char(ch) {
                            v
                        } else {
                            continue;
                        };
                        let (px, py) = (ox + rx as f32 * cell, oy + ry as f32 * cell);
                        cv.rect(px, py, px + cell, py + cell, c, alpha);
                    }
                }
            }
            _ => {}
        }
    }

    match sc.light.as_str() {
        "sunset" => cv.tint([1.0, 0.75, 0.55], 0.5),
        "night" => cv.tint([0.4, 0.5, 0.9], 0.6),
        "neon" => cv.tint([1.0, 0.5, 1.0], 0.4),
        "morning" => cv.tint([1.0, 0.95, 0.8], 0.35),
        "fire" => cv.tint([1.0, 0.55, 0.3], 0.5),
        "moonlight" => cv.tint([0.6, 0.7, 1.0], 0.4),
        _ => {}
    }
    if sc.transition == "fade" && st < 0.4 {
        cv.tint([0.0; 3], 1.0 - st / 0.4);
    }
    if sc.transition == "crossfade" && idx > 0 && st < 0.5 {
        let prev = render(p, off - 1e-3);
        cv.mix(&prev, 1.0 - st / 0.5);
    }
    if p.video.style == "crt" {
        cv.crt();
    }
    cv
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
