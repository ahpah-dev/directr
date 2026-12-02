//! Minimal RGBA software rasterizer.

pub type Rgb = [u8; 3];

pub fn hex(s: &str) -> Rgb {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0xff00ff);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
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

    pub fn gradient(&mut self, top: Rgb, bot: Rgb) {
        for y in 0..self.h {
            let t = y as f32 / (self.h - 1).max(1) as f32;
            for x in 0..self.w {
                for c in 0..3 {
                    self.px[(y * self.w + x) * 4 + c] =
                        (top[c] as f32 + (bot[c] as f32 - top[c] as f32) * t) as u8;
                }
            }
        }
    }

    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.0 {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        for k in 0..3 {
            self.px[i + k] = (self.px[i + k] as f32 * (1.0 - a) + c[k] as f32 * a) as u8;
        }
    }

    /// Axis-aligned rect from corner (x0,y0) to (x1,y1), pixel-snapped.
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, a: f32) {
        let (xa, xb) = (x0.min(x1).round() as i32, x0.max(x1).round() as i32);
        let (ya, yb) = (y0.min(y1).round() as i32, y0.max(y1).round() as i32);
        for y in ya.max(0)..yb.min(self.h as i32) {
            for x in xa.max(0)..xb.min(self.w as i32) {
                self.blend(x, y, c, a);
            }
        }
    }

    /// Line with round caps; `t` is thickness in pixels.
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, c: Rgb, a: f32) {
        let r = t / 2.0;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let (bx0, bx1) = ((x0.min(x1) - r - 1.0) as i32, (x0.max(x1) + r + 1.0) as i32);
        let (by0, by1) = ((y0.min(y1) - r - 1.0) as i32, (y0.max(y1) + r + 1.0) as i32);
        for y in by0.max(0)..=by1.min(self.h as i32 - 1) {
            for x in bx0.max(0)..=bx1.min(self.w as i32 - 1) {
                let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
                let u = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
                let d = ((px - u * dx).powi(2) + (py - u * dy).powi(2)).sqrt();
                self.blend(x, y, c, (r + 0.5 - d).clamp(0.0, 1.0) * a);
            }
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        self.line(cx, cy, cx, cy, r * 2.0, c, a);
    }

    /// Multiply every pixel by `tint` (0..1 per channel), mixed by `k`.
    pub fn tint(&mut self, tint: [f32; 3], k: f32) {
        for p in self.px.chunks_exact_mut(4) {
            for c in 0..3 {
                p[c] = (p[c] as f32 * (1.0 - k + k * tint[c])) as u8;
            }
        }
    }

    /// Draw an RGBA image (bilinear) centered at (cx,cy), scaled to dw x dh.
    pub fn image(&mut self, src: &[u8], sw: usize, sh: usize, cx: f32, cy: f32, dw: f32, dh: f32, a: f32) {
        if dw < 1.0 || dh < 1.0 || sw == 0 || sh == 0 {
            return;
        }
        let (x0, y0) = (cx - dw / 2.0, cy - dh / 2.0);
        for y in (y0.max(0.0) as i32)..(((y0 + dh).ceil() as i32).min(self.h as i32)) {
            for x in (x0.max(0.0) as i32)..(((x0 + dw).ceil() as i32).min(self.w as i32)) {
                let u = ((x as f32 + 0.5 - x0) / dw * sw as f32 - 0.5).clamp(0.0, sw as f32 - 1.0);
                let v = ((y as f32 + 0.5 - y0) / dh * sh as f32 - 0.5).clamp(0.0, sh as f32 - 1.0);
                let (ix, iy) = (u as usize, v as usize);
                let (fx, fy) = (u - ix as f32, v - iy as f32);
                let (jx, jy) = ((ix + 1).min(sw - 1), (iy + 1).min(sh - 1));
                let px = |px_x: usize, px_y: usize, c: usize| src[(px_y * sw + px_x) * 4 + c] as f32;
                let mut col = [0u8; 3];
                for c in 0..3 {
                    let top = px(ix, iy, c) * (1.0 - fx) + px(jx, iy, c) * fx;
                    let bot = px(ix, jy, c) * (1.0 - fx) + px(jx, jy, c) * fx;
                    col[c] = (top * (1.0 - fy) + bot * fy) as u8;
                }
                let al = (px(ix, iy, 3) / 255.0) * a;
                self.blend(x, y, col, al);
            }
        }
    }

    /// Blend `o` over self with weight `k` for `o`.
    pub fn mix(&mut self, o: &Canvas, k: f32) {
        for (a, b) in self.px.iter_mut().zip(&o.px) {
            *a = (*a as f32 * (1.0 - k) + *b as f32 * k) as u8;
        }
    }

    /// Scanlines + vignette.
    pub fn crt(&mut self) {
        let (cx, cy) = (self.w as f32 / 2.0, self.h as f32 / 2.0);
        for y in 0..self.h {
            for x in 0..self.w {
                let (dx, dy) = ((x as f32 - cx) / cx, (y as f32 - cy) / cy);
                let v = 1.0 - 0.35 * (dx * dx + dy * dy) / 2.0;
                let line = if y % 3 == 2 { 0.78 } else { 1.0 };
                for c in 0..3 {
                    let i = (y * self.w + x) * 4 + c;
                    self.px[i] = (self.px[i] as f32 * v * line) as u8;
                }
            }
        }
    }

    pub fn rgb(&self) -> Vec<u8> {
        self.px.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
    }
}
