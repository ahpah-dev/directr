//! Fast RGBA software rasterizer with blend modes, affine transforms, fused lighting & crisp typography.
use crate::fonts::{char_advance, font_ascent_descent, measure_width, parse_tokens, raster_glyph, FontKind};

pub type Rgb = [u8; 3];

pub fn hex(s: &str) -> Rgb {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0xff00ff);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Add,
    Overlay,
}

impl BlendMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "add" => Self::Add,
            "overlay" => Self::Overlay,
            _ => Self::Normal,
        }
    }
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>, // RGBA
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![255; w * h * 4] }
    }

    /// Vertical gradient with optional radial atmospheric glow fused in a single pass.
    pub fn gradient_with_glow(&mut self, top: Rgb, bot: Rgb, gx: f32, gy: f32, radius: f32, glow_col: Rgb, glow_strength: f32) {
        let inv_r2 = 1.0 / (radius * radius).max(1.0);
        let h_m1 = (self.h - 1).max(1) as f32;
        for y in 0..self.h {
            let t = y as f32 / h_m1;
            let row_col = lerp_rgb(top, bot, t);
            let dy = y as f32 - gy;
            let dy2 = dy * dy;
            let row_off = y * self.w * 4;
            if glow_strength <= 0.001 || dy2 >= radius * radius {
                for x in 0..self.w {
                    let i = row_off + x * 4;
                    self.px[i] = row_col[0];
                    self.px[i + 1] = row_col[1];
                    self.px[i + 2] = row_col[2];
                    self.px[i + 3] = 255;
                }
            } else {
                for x in 0..self.w {
                    let dx = x as f32 - gx;
                    let d2 = (dx * dx + dy2) * inv_r2;
                    let i = row_off + x * 4;
                    if d2 < 1.0 {
                        let f = (1.0 - d2) * (1.0 - d2) * glow_strength;
                        self.px[i] = (row_col[0] as f32 + glow_col[0] as f32 * f).min(255.0) as u8;
                        self.px[i + 1] = (row_col[1] as f32 + glow_col[1] as f32 * f).min(255.0) as u8;
                        self.px[i + 2] = (row_col[2] as f32 + glow_col[2] as f32 * f).min(255.0) as u8;
                    } else {
                        self.px[i] = row_col[0];
                        self.px[i + 1] = row_col[1];
                        self.px[i + 2] = row_col[2];
                    }
                    self.px[i + 3] = 255;
                }
            }
        }
    }

    pub fn gradient(&mut self, top: Rgb, bot: Rgb) {
        self.gradient_with_glow(top, bot, 0.0, 0.0, 1.0, [0, 0, 0], 0.0);
    }

    #[inline]
    pub fn blend_mode(&mut self, x: i32, y: i32, c: Rgb, a: f32, mode: BlendMode) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.002 {
            return;
        }
        let a = a.min(1.0);
        let i = (y as usize * self.w + x as usize) * 4;
        if mode == BlendMode::Normal {
            let inv = 1.0 - a;
            self.px[i] = (self.px[i] as f32 * inv + c[0] as f32 * a) as u8;
            self.px[i + 1] = (self.px[i + 1] as f32 * inv + c[1] as f32 * a) as u8;
            self.px[i + 2] = (self.px[i + 2] as f32 * inv + c[2] as f32 * a) as u8;
            return;
        }
        for k in 0..3 {
            let dst = self.px[i + k] as f32 * (1.0 / 255.0);
            let src = c[k] as f32 * (1.0 / 255.0);
            let mixed = match mode {
                BlendMode::Normal => src,
                BlendMode::Multiply => dst * src,
                BlendMode::Screen => 1.0 - (1.0 - dst) * (1.0 - src),
                BlendMode::Add => (dst + src).min(1.0),
                BlendMode::Overlay => {
                    if dst < 0.5 {
                        2.0 * dst * src
                    } else {
                        1.0 - 2.0 * (1.0 - dst) * (1.0 - src)
                    }
                }
            };
            self.px[i + k] = ((dst * (1.0 - a) + mixed * a).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }

    #[inline]
    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        self.blend_mode(x, y, c, a, BlendMode::Normal);
    }

    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, a: f32) {
        if a <= 0.002 {
            return;
        }
        let xa = (x0.min(x1).round() as i32).max(0);
        let xb = (x0.max(x1).round() as i32).min(self.w as i32);
        let ya = (y0.min(y1).round() as i32).max(0);
        let yb = (y0.max(y1).round() as i32).min(self.h as i32);
        let inv = 1.0 - a.min(1.0);
        let a = a.min(1.0);
        for y in ya..yb {
            let row = y as usize * self.w * 4;
            for x in xa..xb {
                let i = row + x as usize * 4;
                if a >= 0.999 {
                    self.px[i] = c[0];
                    self.px[i + 1] = c[1];
                    self.px[i + 2] = c[2];
                } else {
                    self.px[i] = (self.px[i] as f32 * inv + c[0] as f32 * a) as u8;
                    self.px[i + 1] = (self.px[i + 1] as f32 * inv + c[1] as f32 * a) as u8;
                    self.px[i + 2] = (self.px[i + 2] as f32 * inv + c[2] as f32 * a) as u8;
                }
            }
        }
    }

    pub fn rounded_rect_rot(&mut self, cx: f32, cy: f32, w: f32, h: f32, angle_rad: f32, radius: f32, c: Rgb, a: f32, mode: BlendMode) {
        let hw = w * 0.5;
        let hh = h * 0.5;
        if hw < 0.5 || hh < 0.5 || a <= 0.002 {
            return;
        }
        if angle_rad.abs() < 1e-4 && radius <= 2.0 && mode == BlendMode::Normal {
            self.rect(cx - hw, cy - hh, cx + hw, cy + hh, c, a);
            return;
        }
        let r = radius.min(hw).min(hh).max(0.0);
        let (sin_a, cos_a) = angle_rad.sin_cos();
        let bx = (hw * cos_a.abs() + hh * sin_a.abs()) + 2.0;
        let by = (hw * sin_a.abs() + hh * cos_a.abs()) + 2.0;
        let x0 = (cx - bx).floor().max(0.0) as i32;
        let x1 = (cx + bx).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - by).floor().max(0.0) as i32;
        let y1 = (cy + by).ceil().min(self.h as f32 - 1.0) as i32;

        for y in y0..=y1 {
            let py = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let px = x as f32 + 0.5 - cx;
                let lx = px * cos_a + py * sin_a;
                let ly = -px * sin_a + py * cos_a;
                let qx = lx.abs() - (hw - r);
                let qy = ly.abs() - (hh - r);
                let d = if qx > 0.0 && qy > 0.0 {
                    (qx * qx + qy * qy).sqrt() - r
                } else {
                    qx.max(qy) - r
                };
                if d < 0.5 {
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    self.blend_mode(x, y, c, a * cov, mode);
                }
            }
        }
    }

    /// Fast soft elliptical cast shadow without sqrt/powf per pixel.
    pub fn ellipse_shadow(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, _angle_rad: f32, col: Rgb, a: f32) {
        if rx < 1.0 || ry < 1.0 || a <= 0.002 {
            return;
        }
        let inv_rx2 = 1.0 / (rx * rx);
        let inv_ry2 = 1.0 / (ry * ry);
        let x0 = (cx - rx).floor().max(0.0) as i32;
        let x1 = (cx + rx).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - ry).floor().max(0.0) as i32;
        let y1 = (cy + ry).ceil().min(self.h as f32 - 1.0) as i32;

        for y in y0..=y1 {
            let py = y as f32 + 0.5 - cy;
            let py2 = py * py * inv_ry2;
            for x in x0..=x1 {
                let px = x as f32 + 0.5 - cx;
                let d2 = px * px * inv_rx2 + py2;
                if d2 < 1.0 {
                    let f = 1.0 - d2;
                    self.blend_mode(x, y, col, a * f * f, BlendMode::Multiply);
                }
            }
        }
    }

    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, c: Rgb, a: f32) {
        self.line_mode(x0, y0, x1, y1, t, c, a, BlendMode::Normal);
    }

    pub fn line_mode(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, c: Rgb, a: f32, mode: BlendMode) {
        let r = t * 0.5;
        let r_pad2 = (r + 0.5) * (r + 0.5);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let bx0 = ((x0.min(x1) - r - 1.0) as i32).max(0);
        let bx1 = ((x0.max(x1) + r + 1.0) as i32).min(self.w as i32 - 1);
        let by0 = ((y0.min(y1) - r - 1.0) as i32).max(0);
        let by1 = ((y0.max(y1) + r + 1.0) as i32).min(self.h as i32 - 1);
        for y in by0..=by1 {
            let py = y as f32 + 0.5 - y0;
            for x in bx0..=bx1 {
                let px = x as f32 + 0.5 - x0;
                let u = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
                let ex = px - u * dx;
                let ey = py - u * dy;
                let d2 = ex * ex + ey * ey;
                if d2 < r_pad2 {
                    let cov = (r + 0.5 - d2.sqrt()).clamp(0.0, 1.0);
                    self.blend_mode(x, y, c, cov * a, mode);
                }
            }
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        self.line(cx, cy, cx, cy, r * 2.0, c, a);
    }

    pub fn circle_mode(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32, mode: BlendMode) {
        self.line_mode(cx, cy, cx, cy, r * 2.0, c, a, mode);
    }

    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, thickness: f32, c: Rgb, a: f32) {
        let half = thickness * 0.5;
        let x0 = (cx - r - half - 2.0).floor().max(0.0) as i32;
        let x1 = (cx + r + half + 2.0).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - r - half - 2.0).floor().max(0.0) as i32;
        let y1 = (cy + r + half + 2.0).ceil().min(self.h as f32 - 1.0) as i32;
        for y in y0..=y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = (half + 0.5 - (d - r).abs()).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(x, y, c, a * cov);
                }
            }
        }
    }

    pub fn polygon(&mut self, pts: &[(f32, f32)], c: Rgb, a: f32, mode: BlendMode) {
        if pts.len() < 3 || a <= 0.002 {
            return;
        }
        let (mut min_y, mut max_y) = (f32::MAX, f32::MIN);
        for &(_, y) in pts {
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let y0 = min_y.floor().max(0.0) as i32;
        let y1 = max_y.ceil().min(self.h as f32 - 1.0) as i32;
        let mut xs = Vec::with_capacity(pts.len());
        for y in y0..=y1 {
            let fy = y as f32 + 0.5;
            xs.clear();
            for i in 0..pts.len() {
                let (x0, p0) = pts[i];
                let (x1, p1) = pts[(i + 1) % pts.len()];
                if (p0 <= fy && p1 > fy) || (p1 <= fy && p0 > fy) {
                    xs.push(x0 + (fy - p0) / (p1 - p0) * (x1 - x0));
                }
            }
            xs.sort_by(|u, v| u.total_cmp(v));
            for pair in xs.chunks_exact(2) {
                let xa = (pair[0].floor() as i32).max(0);
                let xb = (pair[1].ceil() as i32).min(self.w as i32 - 1);
                for x in xa..=xb {
                    self.blend_mode(x, y, c, a, mode);
                }
            }
        }
    }

    pub fn pie_wedge(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, c: Rgb, a: f32) {
        let span = a1 - a0;
        if span <= 0.001 || r < 1.0 {
            return;
        }
        let steps = ((span * 12.0).ceil() as usize).max(6);
        let mut pts = Vec::with_capacity(steps + 2);
        pts.push((cx, cy));
        for i in 0..=steps {
            let ang = a0 + span * (i as f32 / steps as f32);
            pts.push((cx + ang.cos() * r, cy + ang.sin() * r));
        }
        self.polygon(&pts, c, a, BlendMode::Normal);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn image_xform(
        &mut self,
        src: &[u8],
        sw: usize,
        sh: usize,
        cx: f32,
        cy: f32,
        dw: f32,
        dh: f32,
        angle_rad: f32,
        mirror: bool,
        a: f32,
        light_mul: [f32; 3],
        mode: BlendMode,
    ) {
        if dw < 1.0 || dh < 1.0 || sw == 0 || sh == 0 || a <= 0.002 {
            return;
        }
        let (hw, hh) = (dw * 0.5, dh * 0.5);
        let (sin_a, cos_a) = angle_rad.sin_cos();
        let bx = hw * cos_a.abs() + hh * sin_a.abs() + 1.0;
        let by = hw * sin_a.abs() + hh * cos_a.abs() + 1.0;
        let x0 = (cx - bx).floor().max(0.0) as i32;
        let x1 = (cx + bx).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - by).floor().max(0.0) as i32;
        let y1 = (cy + by).ceil().min(self.h as f32 - 1.0) as i32;
        let inv_dw = 1.0 / dw;
        let inv_dh = 1.0 / dh;

        for y in y0..=y1 {
            let py = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let px = x as f32 + 0.5 - cx;
                let lx = px * cos_a + py * sin_a;
                let ly = -px * sin_a + py * cos_a;
                if lx.abs() > hw || ly.abs() > hh {
                    continue;
                }
                let mut u_norm = (lx + hw) * inv_dw;
                if mirror {
                    u_norm = 1.0 - u_norm;
                }
                let v_norm = (ly + hh) * inv_dh;
                let u = (u_norm * sw as f32 - 0.5).clamp(0.0, sw as f32 - 1.0);
                let v = (v_norm * sh as f32 - 0.5).clamp(0.0, sh as f32 - 1.0);
                let (ix, iy) = (u as usize, v as usize);
                let (fx, fy) = (u - ix as f32, v - iy as f32);
                let (jx, jy) = ((ix + 1).min(sw - 1), (iy + 1).min(sh - 1));
                let i00 = (iy * sw + ix) * 4;
                let i10 = (iy * sw + jx) * 4;
                let i01 = (jy * sw + ix) * 4;
                let i11 = (jy * sw + jx) * 4;
                let al = (src[i00 + 3] as f32 * (1.0 / 255.0)) * a;
                if al <= 0.002 {
                    continue;
                }
                let mut col = [0u8; 3];
                for c in 0..3 {
                    let top = src[i00 + c] as f32 * (1.0 - fx) + src[i10 + c] as f32 * fx;
                    let bot = src[i01 + c] as f32 * (1.0 - fx) + src[i11 + c] as f32 * fx;
                    col[c] = ((top * (1.0 - fy) + bot * fy) * light_mul[c]).clamp(0.0, 255.0) as u8;
                }
                self.blend_mode(x, y, col, al, mode);
            }
        }
    }

    pub fn image(&mut self, src: &[u8], sw: usize, sh: usize, cx: f32, cy: f32, dw: f32, dh: f32, a: f32) {
        self.image_xform(src, sw, sh, cx, cy, dw, dh, 0.0, false, a, [1.0, 1.0, 1.0], BlendMode::Normal);
    }

    pub fn magnify_circle(&mut self, cx: f32, cy: f32, r: f32, zoom: f32, rim: Rgb, a: f32) {
        if r < 2.0 || a <= 0.01 {
            return;
        }
        let snap = self.px.clone();
        let x0 = (cx - r).floor().max(0.0) as i32;
        let x1 = (cx + r).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - r).floor().max(0.0) as i32;
        let y1 = (cy + r).ceil().min(self.h as f32 - 1.0) as i32;
        let r2 = r * r;
        for y in y0..=y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let sx = (cx + dx / zoom).clamp(0.0, self.w as f32 - 1.0) as usize;
                    let sy = (cy + dy / zoom).clamp(0.0, self.h as f32 - 1.0) as usize;
                    let si = (sy * self.w + sx) * 4;
                    let col = [snap[si], snap[si + 1], snap[si + 2]];
                    let cov = (r - d2.sqrt()).clamp(0.0, 1.0);
                    self.blend(x, y, col, a * cov);
                }
            }
        }
        self.circle(cx - r * 0.3, cy - r * 0.3, r * 0.16, [255, 255, 255], a * 0.22);
        self.ring(cx, cy, r, (r * 0.14).max(2.5), rim, a);
    }

    /// Render crisp anti-aliased text with `[highlight]` pills centered accurately around the baseline.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_rich_text(
        &mut self,
        text: &str,
        cx: f32,
        cy: f32,
        px_size: f32,
        max_w: f32,
        kind: FontKind,
        col: Rgb,
        hl_bg: Rgb,
        hl_fg: Rgb,
        alpha: f32,
        word_limit: usize,
        shadow: bool,
        glow: bool,
        angle_rad: f32,
    ) {
        self.draw_rich_text_locked(text, cx, cy, px_size, max_w, kind, col, hl_bg, hl_fg, alpha, word_limit, shadow, glow, angle_rad, None);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_rich_text_locked(
        &mut self,
        text: &str,
        cx: f32,
        cy: f32,
        px_size: f32,
        max_w: f32,
        kind: FontKind,
        col: Rgb,
        hl_bg: Rgb,
        hl_fg: Rgb,
        alpha: f32,
        word_limit: usize,
        shadow: bool,
        glow: bool,
        angle_rad: f32,
        active_word: Option<usize>,
    ) {
        if text.trim().is_empty() || px_size < 4.0 || alpha <= 0.002 {
            return;
        }
        let font = crate::fonts::get_font(kind);
        let (ascent, descent) = font_ascent_descent(font, px_size);
        let cap_h = (ascent + descent * 0.25).max(px_size * 0.72);
        let mut raw_lines = parse_tokens(text);
        if let Some(aw) = active_word {
            let mut g_idx = 0usize;
            for line in &mut raw_lines {
                for w in line.iter_mut() {
                    if g_idx == aw {
                        w.highlight = true;
                    }
                    g_idx += 1;
                }
            }
        }
        let space_w = px_size * 0.28;
        let pad_x = px_size * 0.18;
        let line_h = px_size * 1.24;

        let mut lines: Vec<Vec<crate::fonts::TextWord>> = Vec::new();
        for rw in raw_lines {
            if rw.is_empty() {
                lines.push(Vec::new());
                continue;
            }
            let mut cur_line = Vec::new();
            let mut cur_w = 0.0f32;
            for w in rw {
                let ww = measure_width(font, &w.text, px_size) + if w.highlight { pad_x * 2.0 } else { 0.0 };
                if !cur_line.is_empty() && cur_w + space_w + ww > max_w {
                    lines.push(cur_line);
                    cur_line = vec![w];
                    cur_w = ww;
                } else {
                    if !cur_line.is_empty() {
                        cur_w += space_w;
                    }
                    cur_w += ww;
                    cur_line.push(w);
                }
            }
            if !cur_line.is_empty() {
                lines.push(cur_line);
            }
        }

        let total_h = lines.len().max(1) as f32 * line_h;
        let (sin_a, cos_a) = angle_rad.sin_cos();
        let has_rot = angle_rad.abs() >= 1e-4;
        let rot = |lx: f32, ly: f32| -> (f32, f32) {
            if !has_rot {
                (cx + lx, cy + ly)
            } else {
                (cx + lx * cos_a - ly * sin_a, cy + lx * sin_a + ly * cos_a)
            }
        };

        let mut words_drawn = 0usize;
        for (li, line) in lines.iter().enumerate() {
            let mut line_w = 0.0f32;
            let mut word_widths = Vec::with_capacity(line.len());
            for (wi, w) in line.iter().enumerate() {
                let tw = measure_width(font, &w.text, px_size);
                let box_w = tw + if w.highlight { pad_x * 2.0 } else { 0.0 };
                word_widths.push((tw, box_w));
                line_w += box_w;
                if wi + 1 < line.len() {
                    line_w += space_w;
                }
            }
            let mut pen_x = -line_w * 0.5;
            // Center the cap height inside line_h
            let base_y = -total_h * 0.5 + li as f32 * line_h + (line_h - cap_h) * 0.5;

            for (wi, w) in line.iter().enumerate() {
                if words_drawn >= word_limit {
                    return;
                }
                words_drawn += 1;
                let (tw, box_w) = word_widths[wi];
                if w.highlight {
                    let box_h = cap_h + px_size * 0.24;
                    let box_cy = base_y + ascent * 0.55;
                    let (bcx, bcy) = rot(pen_x + box_w * 0.5, box_cy);
                    if shadow {
                        self.rounded_rect_rot(bcx + px_size * 0.05, bcy + px_size * 0.07, box_w, box_h, angle_rad, px_size * 0.11, [0, 0, 0], alpha * 0.45, BlendMode::Normal);
                    }
                    self.rounded_rect_rot(bcx, bcy, box_w, box_h, angle_rad, px_size * 0.11, hl_bg, alpha, BlendMode::Normal);
                    pen_x += pad_x;
                }

                let fg = if w.highlight { hl_fg } else { col };
                let sh_off = (px_size * 0.055).max(1.0).round() as i32;
                let mut gx = pen_x;
                for ch in w.text.chars() {
                    let entry = raster_glyph(kind, ch, px_size);
                    let (xo, yo, gw, gh, ref mask) = *entry;
                    let adv = char_advance(font, ch, px_size);
                    if gw > 0 && gh > 0 {
                        for gy in 0..gh {
                            let row_off = gy * gw;
                            for gxx in 0..gw {
                                let mb = mask[row_off + gxx];
                                if mb < 3 {
                                    continue;
                                }
                                let m = mb as f32 * (1.0 / 255.0);
                                let lx = gx + xo as f32 + gxx as f32;
                                let ly = base_y + yo as f32 + gy as f32;
                                let (sx, sy) = rot(lx, ly);
                                let ix = sx.round() as i32;
                                let iy = sy.round() as i32;
                                if shadow && !w.highlight {
                                    self.blend(ix + sh_off, iy + sh_off, [0, 0, 0], alpha * m * 0.55);
                                }
                                if glow {
                                    self.blend_mode(ix - 1, iy, fg, alpha * m * 0.25, BlendMode::Add);
                                    self.blend_mode(ix + 1, iy, fg, alpha * m * 0.25, BlendMode::Add);
                                    self.blend_mode(ix, iy - 1, fg, alpha * m * 0.25, BlendMode::Add);
                                    self.blend_mode(ix, iy + 1, fg, alpha * m * 0.25, BlendMode::Add);
                                }
                                self.blend(ix, iy, fg, alpha * m);
                            }
                        }
                    }
                    gx += adv;
                }
                pen_x += tw + if w.highlight { pad_x } else { 0.0 } + space_w;
            }
        }
    }

    pub fn tint(&mut self, tint: [f32; 3], k: f32) {
        let base = 1.0 - k;
        let mul = [base + k * tint[0], base + k * tint[1], base + k * tint[2]];
        for p in self.px.chunks_exact_mut(4) {
            p[0] = (p[0] as f32 * mul[0]).clamp(0.0, 255.0) as u8;
            p[1] = (p[1] as f32 * mul[1]).clamp(0.0, 255.0) as u8;
            p[2] = (p[2] as f32 * mul[2]).clamp(0.0, 255.0) as u8;
        }
    }

    /// Fused single-pass lighting + vignette + film grain (zero sqrt/powf per pixel!).
    #[allow(clippy::too_many_arguments)]
    pub fn post_light_vignette_grain(
        &mut self,
        do_light: bool,
        lx: f32,
        ly: f32,
        radius: f32,
        color: Rgb,
        intensity: f32,
        ambient: f32,
        pattern: &str,
        time: f32,
        vignette_str: f32,
        grain_amt: f32,
    ) {
        let (w, h) = (self.w as f32, self.h as f32);
        let r = (radius * w.max(h)).max(24.0);
        let inv_r2 = 1.0 / (r * r);
        let cx = lx * w;
        let cy = ly * h;
        let lrgb = [color[0] as f32 / 255.0, color[1] as f32 / 255.0, color[2] as f32 / 255.0];
        let flicker = if pattern == "candle" { 0.92 + 0.08 * (time * 13.0).sin() * (time * 23.0).cos() } else { 1.0 };
        let is_blinds = pattern == "blinds";
        let is_rim = pattern == "rim";
        let half_w = w * 0.5;
        let half_h = h * 0.5;
        let inv_hw = 1.0 / half_w.max(1.0);
        let inv_hh = 1.0 / half_h.max(1.0);
        let mut seed = ((time * 24.0) as u64).wrapping_mul(747796405).wrapping_add(2891336453);
        let grain_scale = grain_amt * 255.0;

        for y in 0..self.h {
            let fy = y as f32;
            let dy = fy - cy;
            let dy2 = dy * dy;
            let vy = (fy - half_h) * inv_hh;
            let vy2 = vy * vy;
            let row = y * self.w * 4;
            for x in 0..self.w {
                let fx = x as f32;
                let vx = (fx - half_w) * inv_hw;
                let vig = if vignette_str > 0.01 {
                    (1.0 - vignette_str * (vx * vx + vy2) * 0.5).clamp(0.08, 1.0)
                } else {
                    1.0
                };
                let (lr, lg, lb) = if do_light {
                    let dx = fx - cx;
                    let d2 = (dx * dx + dy2) * inv_r2;
                    let mut spot = if d2 < 1.0 {
                        let f = 1.0 - d2;
                        f * f * intensity * flicker
                    } else {
                        0.0
                    };
                    if is_blinds {
                        let band = ((fy / (h * 0.08) + fx / (w * 0.25)) * std::f32::consts::PI).sin();
                        spot *= if band > -0.15 { 1.0 } else { 0.25 };
                    } else if is_rim {
                        let edge = (vx.abs()).clamp(0.0, 1.0);
                        spot = spot * 0.5 + edge * edge * intensity * 0.65;
                    }
                    (
                        (ambient + spot * lrgb[0]) * vig,
                        (ambient + spot * lrgb[1]) * vig,
                        (ambient + spot * lrgb[2]) * vig,
                    )
                } else {
                    (vig, vig, vig)
                };

                let n = if grain_amt > 0.001 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    (((seed >> 48) as i32 & 0xFF) as f32 / 127.5 - 1.0) * grain_scale
                } else {
                    0.0
                };

                let i = row + x * 4;
                self.px[i] = (self.px[i] as f32 * lr + n).clamp(0.0, 255.0) as u8;
                self.px[i + 1] = (self.px[i + 1] as f32 * lg + n).clamp(0.0, 255.0) as u8;
                self.px[i + 2] = (self.px[i + 2] as f32 * lb + n).clamp(0.0, 255.0) as u8;
            }
        }
    }

    pub fn pixelate(&mut self, block: usize) {
        if block <= 1 {
            return;
        }
        for y0 in (0..self.h).step_by(block) {
            for x0 in (0..self.w).step_by(block) {
                let sx = (x0 + block / 2).min(self.w - 1);
                let sy = (y0 + block / 2).min(self.h - 1);
                let si = (sy * self.w + sx) * 4;
                let col = [self.px[si], self.px[si + 1], self.px[si + 2]];
                for y in y0..(y0 + block).min(self.h) {
                    for x in x0..(x0 + block).min(self.w) {
                        let i = (y * self.w + x) * 4;
                        self.px[i] = col[0];
                        self.px[i + 1] = col[1];
                        self.px[i + 2] = col[2];
                    }
                }
            }
        }
    }

    pub fn bloom(&mut self, threshold: u8, strength: f32) {
        if strength <= 0.01 || self.w < 4 || self.h < 4 {
            return;
        }
        let bw = (self.w / 4).max(1);
        let bh = (self.h / 4).max(1);
        let mut small = vec![[0.0f32; 3]; bw * bh];
        for y in 0..bh {
            for x in 0..bw {
                let si = ((y * 4).min(self.h - 1) * self.w + (x * 4).min(self.w - 1)) * 4;
                for c in 0..3 {
                    let v = self.px[si + c];
                    if v > threshold {
                        small[y * bw + x][c] = (v - threshold) as f32 / (255 - threshold).max(1) as f32;
                    }
                }
            }
        }
        let mut tmp = vec![[0.0f32; 3]; bw * bh];
        for y in 0..bh {
            for x in 0..bw {
                let mut acc = [0.0f32; 3];
                for dx in -2i32..=2 {
                    let nx = (x as i32 + dx).clamp(0, bw as i32 - 1) as usize;
                    for c in 0..3 {
                        acc[c] += small[y * bw + nx][c] * 0.2;
                    }
                }
                tmp[y * bw + x] = acc;
            }
        }
        for y in 0..bh {
            for x in 0..bw {
                let mut acc = [0.0f32; 3];
                for dy in -2i32..=2 {
                    let ny = (y as i32 + dy).clamp(0, bh as i32 - 1) as usize;
                    for c in 0..3 {
                        acc[c] += tmp[ny * bw + x][c] * 0.2;
                    }
                }
                small[y * bw + x] = acc;
            }
        }
        let gain = strength * 255.0;
        for y in 0..self.h {
            let sy = (y * bh / self.h).min(bh - 1);
            for x in 0..self.w {
                let sx = (x * bw / self.w).min(bw - 1);
                let g = small[sy * bw + sx];
                let i = (y * self.w + x) * 4;
                for c in 0..3 {
                    self.px[i + c] = (self.px[i + c] as f32 + g[c] * gain).min(255.0) as u8;
                }
            }
        }
    }

    /// Restores pixels from `before_px` wherever the mask rejects them (`!inside` or `inside` when inverted).
    pub fn apply_poly_restore(&mut self, poly: &[(f32, f32)], invert: bool, before_px: &[u8]) {
        if poly.len() < 3 || before_px.len() != self.px.len() {
            return;
        }
        for y in 0..self.h {
            let fy = y as f32 + 0.5;
            let row = y * self.w * 4;
            for x in 0..self.w {
                let fx = x as f32 + 0.5;
                let mut inside = false;
                let mut j = poly.len() - 1;
                for i in 0..poly.len() {
                    let (xi, yi) = poly[i];
                    let (xj, yj) = poly[j];
                    if ((yi > fy) != (yj > fy)) && (fx < (xj - xi) * (fy - yi) / (yj - yi + 1e-6) + xi) {
                        inside = !inside;
                    }
                    j = i;
                }
                if inside == invert {
                    let i = row + x * 4;
                    self.px[i..i + 4].copy_from_slice(&before_px[i..i + 4]);
                }
            }
        }
    }

    pub fn draw_neon_grid(&mut self, gy: f32, col: Rgb, alpha: f32) {
        let w = self.w as f32;
        let h = self.h as f32;
        let horizon = gy.clamp(0.0, h - 4.0);
        for i in 1..=8 {
            let f = (i as f32 / 8.0).powi(2);
            let y = horizon + f * (h - horizon);
            self.line(0.0, y, w, y, 1.1, col, alpha * (0.25 + 0.45 * f));
        }
        let cx = w * 0.5;
        for k in -6i32..=6 {
            let bx = cx + k as f32 * (w * 0.14);
            let tx = cx + k as f32 * (w * 0.032);
            self.line(tx, horizon, bx, h, 1.1, col, alpha * 0.38);
        }
    }

    pub fn mix(&mut self, o: &Canvas, k: f32) {
        let inv = 1.0 - k;
        for (a, b) in self.px.iter_mut().zip(&o.px) {
            *a = (*a as f32 * inv + *b as f32 * k) as u8;
        }
    }

    pub fn crt(&mut self) {
        let (cx, cy) = (self.w as f32 * 0.5, self.h as f32 * 0.5);
        for y in 0..self.h {
            let dy = (y as f32 - cy) / cy;
            let line = if y % 3 == 2 { 0.78 } else { 1.0 };
            for x in 0..self.w {
                let dx = (x as f32 - cx) / cx;
                let v = (1.0 - 0.35 * (dx * dx + dy * dy) * 0.5) * line;
                let i = (y * self.w + x) * 4;
                self.px[i] = (self.px[i] as f32 * v) as u8;
                self.px[i + 1] = (self.px[i + 1] as f32 * v) as u8;
                self.px[i + 2] = (self.px[i + 2] as f32 * v) as u8;
            }
        }
    }

    pub fn rgb(&self) -> Vec<u8> {
        self.px.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
    }
}
