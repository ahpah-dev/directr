//! Vector TrueType font loading & fast text measurement/rasterization via `ab_glyph`.
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontKind {
    Sans,
    Bold,
    Serif,
    Mono,
    Pixel,
}

impl FontKind {
    pub fn from_str(s: &str) -> Self {
        match s {
            "bold" | "impact" | "display" => Self::Bold,
            "serif" | "editorial" => Self::Serif,
            "mono" | "typewriter" => Self::Mono,
            "pixel" => Self::Pixel,
            _ => Self::Sans,
        }
    }
}

fn load_system_font(candidates: &[&str]) -> Option<FontArc> {
    let dirs: &[&str] = &[
        "C:\\Windows\\Fonts",
        "/System/Library/Fonts",
        "/System/Library/Fonts/Supplemental",
        "/Library/Fonts",
        "/usr/share/fonts/truetype",
        "/usr/share/fonts/TTF",
    ];
    for name in candidates {
        for dir in dirs {
            let p = std::path::Path::new(dir).join(name);
            if let Ok(bytes) = std::fs::read(&p) {
                if let Ok(font) = FontArc::try_from_vec(bytes) {
                    return Some(font);
                }
            }
        }
    }
    None
}

pub fn get_font(kind: FontKind) -> &'static FontArc {
    static SANS: OnceLock<FontArc> = OnceLock::new();
    static BOLD: OnceLock<FontArc> = OnceLock::new();
    static SERIF: OnceLock<FontArc> = OnceLock::new();
    static MONO: OnceLock<FontArc> = OnceLock::new();

    match kind {
        FontKind::Bold => BOLD.get_or_init(|| {
            load_system_font(&["impact.ttf", "segoeuib.ttf", "arialbd.ttf", "Impact.ttf", "Arial Bold.ttf", "DejaVuSans-Bold.ttf"])
                .unwrap_or_else(|| FontArc::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT).expect("embedded font"))
        }),
        FontKind::Serif => SERIF.get_or_init(|| {
            load_system_font(&["georgiab.ttf", "georgia.ttf", "timesbd.ttf", "Georgia.ttf", "Times New Roman.ttf", "DejaVuSerif-Bold.ttf"])
                .unwrap_or_else(|| FontArc::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT).expect("embedded font"))
        }),
        FontKind::Mono => MONO.get_or_init(|| {
            FontArc::try_from_slice(epaint_default_fonts::HACK_REGULAR).expect("embedded mono font")
        }),
        FontKind::Sans | FontKind::Pixel => SANS.get_or_init(|| {
            load_system_font(&["seguisb.ttf", "segoeui.ttf", "arial.ttf", "Helvetica.ttc", "DejaVuSans.ttf"])
                .unwrap_or_else(|| FontArc::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT).expect("embedded font"))
        }),
    }
}

/// Measure width of a string in pixels for a given font & scale.
pub fn measure_width(font: &FontArc, text: &str, px: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(px));
    let mut w = 0.0f32;
    let mut prev = None;
    for ch in text.chars() {
        let gid = scaled.glyph_id(ch);
        if let Some(p) = prev {
            w += scaled.kern(p, gid);
        }
        w += scaled.h_advance(gid);
        prev = Some(gid);
    }
    w
}

/// Ascent and descent in pixels for `px` scale.
pub fn font_ascent_descent(font: &FontArc, px: f32) -> (f32, f32) {
    let scaled = font.as_scaled(PxScale::from(px));
    (scaled.ascent(), scaled.descent())
}

#[inline]
pub fn char_advance(font: &FontArc, ch: char, px: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(px));
    scaled.h_advance(scaled.glyph_id(ch))
}

#[derive(Clone, Debug)]
pub struct TextWord {
    pub text: String,
    pub highlight: bool,
}

/// Parse text where `[words]` triggers highlight box styling.
pub fn parse_tokens(text: &str) -> Vec<Vec<TextWord>> {
    let mut lines_out = Vec::new();
    for raw_line in text.split('\n') {
        let mut words = Vec::new();
        let mut cur = String::new();
        let mut in_hl = false;
        for ch in raw_line.chars() {
            match ch {
                '[' => {
                    if !cur.trim().is_empty() {
                        for w in cur.split_whitespace() {
                            words.push(TextWord { text: w.to_string(), highlight: in_hl });
                        }
                    }
                    cur.clear();
                    in_hl = true;
                }
                ']' => {
                    if !cur.trim().is_empty() {
                        for w in cur.split_whitespace() {
                            words.push(TextWord { text: w.to_string(), highlight: true });
                        }
                    }
                    cur.clear();
                    in_hl = false;
                }
                c if c.is_whitespace() => {
                    if !cur.is_empty() {
                        words.push(TextWord { text: std::mem::take(&mut cur), highlight: in_hl });
                    }
                }
                c => cur.push(c),
            }
        }
        if !cur.is_empty() {
            words.push(TextWord { text: cur, highlight: in_hl });
        }
        lines_out.push(words);
    }
    lines_out
}

pub type GlyphEntry = Arc<(i32, i32, usize, usize, Vec<u8>)>;

/// Cached rasterized glyph coverage map. Returns Arc so no per-char Vec clone happens.
pub fn raster_glyph(kind: FontKind, ch: char, px: f32) -> GlyphEntry {
    static CACHE: OnceLock<Mutex<HashMap<(FontKind, char, u32), GlyphEntry>>> = OnceLock::new();
    let q = (px.max(4.0) * 2.0).round() as u32;
    let key = (kind, ch, q);
    let mut map = CACHE.get_or_init(Default::default).lock().unwrap();
    if let Some(hit) = map.get(&key) {
        return hit.clone();
    }
    if map.len() > 8000 {
        map.clear();
    }
    let font = get_font(kind);
    let real_px = q as f32 * 0.5;
    let scaled = font.as_scaled(PxScale::from(real_px));
    let glyph = scaled.glyph_id(ch).with_scale_and_position(PxScale::from(real_px), ab_glyph::point(0.0, scaled.ascent()));
    let entry = if let Some(og) = font.outline_glyph(glyph) {
        let bb = og.px_bounds();
        let w = (bb.width().ceil() as i32).max(0) as usize;
        let h = (bb.height().ceil() as i32).max(0) as usize;
        let mut buf = vec![0u8; w * h];
        og.draw(|x, y, c| {
            let idx = y as usize * w + x as usize;
            if idx < buf.len() {
                buf[idx] = (c.clamp(0.0, 1.0) * 255.0) as u8;
            }
        });
        Arc::new((bb.min.x.floor() as i32, bb.min.y.floor() as i32, w, h, buf))
    } else {
        Arc::new((0, 0, 0, 0, Vec::new()))
    };
    map.insert(key, entry.clone());
    entry
}
