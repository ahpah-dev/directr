//! Timeline rows: scene clips, item layers and audio tracks.
use crate::app::{Sel, Studio};
use crate::theme::*;
use crate::timeline::*;
use crate::wave;
use directr::scene::render;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Rect, Sense, Stroke, StrokeKind, TextureOptions};

const H: f32 = 7.0; // edge handle width

impl Studio {
    /// Re-render one preview thumbnail per scene whenever the project changed.
    fn refresh_thumbs(&mut self, ctx: &egui::Context) {
        let n = self.proj.scenes.len();
        if self.thumb_ver == self.version && self.thumbs.len() == n {
            return;
        }
        let (vw, vh) = (self.proj.video.width.max(1), self.proj.video.height.max(1));
        let mut pp = self.proj.clone();
        pp.video.width = 160;
        pp.video.height = (160 * vh / vw).max(1);
        let mut off = 0.0;
        let mut out = Vec::with_capacity(n);
        for (i, s) in self.proj.scenes.iter().enumerate() {
            let cv = render(&pp, off + s.duration * 0.4);
            let img = egui::ColorImage::from_rgb([cv.w, cv.h], &cv.rgb());
            out.push(Some(ctx.load_texture(format!("thumb{i}"), img, TextureOptions::LINEAR)));
            off += s.duration;
        }
        self.thumbs = out;
        self.thumb_ver = self.version;
    }

    pub(crate) fn tl_scene_track(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, acts: &mut Vec<Act>) {
        self.refresh_thumbs(ui.ctx());
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        let aspect = self.proj.video.width as f32 / self.proj.video.height.max(1) as f32;
        let alt = ui.ctx().input(|i| i.modifiers.alt);
        let mut drop_at: Option<f32> = None;
        let mut off = 0.0f32;
        for i in 0..self.proj.scenes.len() {
            let (dur, transition) = (self.proj.scenes[i].duration, self.proj.scenes[i].transition.clone());
            let r = Rect::from_min_max(pos2(geo.x(off) + 1.0, y), pos2(geo.x(off + dur) - 1.0, y + SCENE_H));
            if clip_visible(&geo, r) {
                let selected = matches!(self.sel, Sel::Scene(s) | Sel::Item(s, _) if s == i);
                cp.rect_filled(r, 6.0, dim(SCENE_COL, selected));
                if let Some(Some(tex)) = self.thumbs.get(i) {
                    let tw = SCENE_H * aspect;
                    let tiles = ((r.width() / tw).ceil() as usize).min(60);
                    for k in 0..tiles {
                        let x = r.left() + k as f32 * tw;
                        let tr = Rect::from_min_max(pos2(x, r.top() + 1.0), pos2((x + tw).min(r.right() - 1.0), r.bottom() - 1.0));
                        if tr.width() > 2.0 && clip_visible(&geo, tr) {
                            let u = tr.width() / tw;
                            cp.image(tex.id(), tr, Rect::from_min_max(pos2(0.0, 0.0), pos2(u, 1.0)), Color32::from_white_alpha(if selected { 235 } else { 165 }));
                        }
                    }
                }
                let label = format!("Scene {} · {:.1}s", i + 1, dur);
                let lr = Rect::from_min_size(r.min + vec2(4.0, 4.0), vec2(label.len() as f32 * 6.4 + 10.0, 16.0)).intersect(r);
                cp.rect_filled(lr, 4.0, Color32::from_black_alpha(150));
                cp.text(lr.left_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(11.0), Color32::WHITE);
                if i > 0 && transition != "cut" {
                    cp.circle_filled(pos2(r.left(), r.center().y), 6.0, ACCENT);
                }
                if selected {
                    cp.rect_stroke(r, 6.0, Stroke::new(2.0, ACCENT), StrokeKind::Inside);
                }
            }
            let body = Rect::from_min_max(r.min, pos2(r.right() - H, r.bottom())).intersect(geo.clip);
            let resp = ui.interact(body, egui::Id::unique(("tl_scene", i)), Sense::click_and_drag());
            if resp.drag_started() {
                acts.push(Act::Select(Sel::Scene(i)));
            }
            if resp.clicked() {
                acts.push(Act::Select(Sel::Scene(i)));
                if let Some(p) = resp.interact_pointer_pos() {
                    acts.push(Act::Seek(geo.t(p.x)));
                }
            }
            if resp.dragged() {
                if let Some(ptr) = resp.interact_pointer_pos() {
                    let (new, edge) = self.drop_slot(i, geo.t(ptr.x));
                    drop_at = Some(edge);
                    if resp.drag_stopped() && new != i {
                        acts.push(Act::MoveScene(i, new));
                    }
                }
            }
            if resp.drag_stopped() {
                if let Some(ptr) = ui.ctx().pointer_interact_pos() {
                    let (new, _) = self.drop_slot(i, geo.t(ptr.x));
                    if new != i {
                        acts.push(Act::MoveScene(i, new));
                    }
                }
            }
            // right-edge trim
            let h = ui.interact(Rect::from_min_max(pos2(r.right() - H, r.top()), pos2(r.right() + 2.0, r.bottom())).intersect(geo.clip), egui::Id::unique(("tl_scene_edge", i)), Sense::drag());
            edge_cursor(ui, &h);
            if h.dragged() {
                if let Some(ptr) = h.interact_pointer_pos() {
                    acts.push(Act::SceneDur(i, self.snap_t(geo.t(ptr.x), geo.px, alt) - off));
                }
            }
            off += dur;
        }
        if let Some(t) = drop_at {
            let x = geo.x(t);
            cp.line_segment([pos2(x, y - 3.0), pos2(x, y + SCENE_H + 3.0)], Stroke::new(3.0, ACCENT));
        }
    }

    /// Which slot a dragged scene would drop into, and the x-time of that slot's edge.
    fn drop_slot(&self, dragged: usize, t: f32) -> (usize, f32) {
        let mut off = 0.0;
        let mut others = vec![]; // (start, end) of the other scenes
        for (j, s) in self.proj.scenes.iter().enumerate() {
            if j != dragged {
                others.push((off, off + s.duration));
            }
            off += s.duration;
        }
        let new = others.iter().filter(|(a, b)| (a + b) / 2.0 < t).count();
        let edge = if new == 0 { 0.0 } else { others[new - 1].1 };
        (new, edge)
    }

    pub(crate) fn tl_item_lanes(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, lanes: usize, acts: &mut Vec<Act>) {
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        let alt = ui.ctx().input(|i| i.modifiers.alt);
        for l in 0..lanes {
            let r = Rect::from_min_max(pos2(geo.clip.left(), y + l as f32 * LANE_H), pos2(geo.clip.right(), y + (l + 1) as f32 * LANE_H));
            if l % 2 == 0 {
                cp.rect_filled(r, 0.0, BG1.gamma_multiply(0.55));
            }
        }
        let mut off = 0.0f32;
        for i in 0..self.proj.scenes.len() {
            let dur = self.proj.scenes[i].duration;
            for j in 0..self.proj.scenes[i].item.len() {
                let it = &self.proj.scenes[i].item[j];
                let (start, end) = (it.start.min(dur), it.end.unwrap_or(dur).clamp(it.start + 0.05, dur.max(it.start + 0.05)));
                let (has_end, kind) = (it.end.is_some(), it.kind.clone());
                let label = match kind.as_str() {
                    "text" => format!("T  {}", it.text),
                    "sprite" => format!("{}", it.sprite),
                    "image" => format!("{}", std::path::Path::new(&it.file).file_name().map_or("image".into(), |f| f.to_string_lossy().to_string())),
                    k => k.to_string(),
                };
                let r = Rect::from_min_max(pos2(geo.x(off + start), y + j as f32 * LANE_H + 2.0), pos2(geo.x(off + end), y + (j + 1) as f32 * LANE_H - 2.0));
                if !clip_visible(&geo, r) {
                    continue;
                }
                let selected = self.sel == Sel::Item(i, j);
                cp.rect_filled(r, 5.0, dim(item_color(&kind), selected));
                cp.with_clip_rect(r.intersect(geo.clip)).text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(11.0), Color32::WHITE);
                if selected {
                    cp.rect_stroke(r, 5.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
                }
                let body = Rect::from_min_max(pos2(r.left() + H, r.top()), pos2(r.right() - H, r.bottom())).intersect(geo.clip);
                let resp = ui.interact(body, egui::Id::unique(("tl_item", i, j)), Sense::click_and_drag());
                let orig = (start, end);
                if resp.clicked() || resp.drag_started() {
                    acts.push(Act::Select(Sel::Item(i, j)));
                    if resp.drag_started() {
                        self.drag_orig = orig;
                    }
                }
                let press = ui.input(|i| i.pointer.press_origin());
                if resp.dragged() {
                    if let (Some(ptr), Some(pr)) = (resp.interact_pointer_pos(), press) {
                        let (os, oe) = self.drag_orig;
                        let ns = (self.snap_t(off + os + (ptr.x - pr.x) / geo.px, geo.px, alt) - off).clamp(0.0, (dur - (oe - os)).max(0.0));
                        acts.push(Act::Item(i, j, ns, has_end.then_some(ns + (oe - os))));
                    }
                }
                for (side, hr) in [(0, Rect::from_min_max(r.min, pos2(r.left() + H, r.bottom()))), (1, Rect::from_min_max(pos2(r.right() - H, r.top()), r.max))] {
                    let hr = hr.intersect(geo.clip);
                    let h = ui.interact(hr, egui::Id::unique(("tl_item_edge", i, j, side)), Sense::drag());
                    edge_cursor(ui, &h);
                    if h.drag_started() {
                        self.drag_orig = orig;
                    }
                    if let (true, Some(ptr), Some(pr)) = (h.dragged(), h.interact_pointer_pos(), press) {
                        let (os, oe) = self.drag_orig;
                        let d = (ptr.x - pr.x) / geo.px;
                        if side == 0 {
                            let ns = (self.snap_t(off + os + d, geo.px, alt) - off).clamp(0.0, oe - 0.1);
                            acts.push(Act::Item(i, j, ns, has_end.then_some(oe)));
                        } else {
                            let ne = (self.snap_t(off + oe + d, geo.px, alt) - off).clamp(os + 0.1, dur);
                            acts.push(Act::Item(i, j, os, Some(ne)));
                        }
                    }
                }
            }
            off += dur;
        }
    }

    pub(crate) fn tl_audio_tracks(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, acts: &mut Vec<Act>) {
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        let alt = ui.ctx().input(|i| i.modifiers.alt);
        if self.proj.audio.is_empty() {
            cp.text(pos2(geo.clip.left() + 12.0, y + AUDIO_H / 2.0), Align2::LEFT_CENTER, "No audio yet. Media tab → Import audio (WAV)", FontId::proportional(11.5), MUTED);
            return;
        }
        for k in 0..self.proj.audio.len() {
            let a = &self.proj.audio[k];
            let w = wave::get(&a.file);
            let dur = w.as_ref().map_or(1.0, |w| w.dur);
            let ry = y + k as f32 * (AUDIO_H + 3.0);
            let r = Rect::from_min_max(pos2(geo.x(a.start), ry), pos2(geo.x(a.start + dur), ry + AUDIO_H));
            if !clip_visible(&geo, r) {
                continue;
            }
            let selected = self.sel == Sel::Audio(k);
            cp.rect_filled(r, 5.0, dim(AUDIO_COL, selected).gamma_multiply(0.6));
            if let Some(w) = &w {
                let (x0, x1) = (r.left().max(geo.clip.left()), r.right().min(geo.clip.right()));
                let mut x = x0;
                while x < x1 {
                    let idx = (((x - r.left()) / r.width()) * w.peaks.len() as f32) as usize;
                    let a = w.peaks.get(idx.min(w.peaks.len() - 1)).copied().unwrap_or(0.0) * a_vol(self, k);
                    let hh = (a * AUDIO_H * 0.46).max(0.5);
                    cp.line_segment([pos2(x, r.center().y - hh), pos2(x, r.center().y + hh)], Stroke::new(1.5, dim(Color32::from_rgb(150, 255, 200), selected)));
                    x += 2.0;
                }
            }
            let name = std::path::Path::new(&self.proj.audio[k].file).file_name().map_or("audio".into(), |f| f.to_string_lossy().to_string());
            cp.text(r.left_top() + vec2(6.0, 3.0), Align2::LEFT_TOP, name, FontId::proportional(10.5), Color32::WHITE);
            if selected {
                cp.rect_stroke(r, 5.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
            }
            let resp = ui.interact(r.intersect(geo.clip), egui::Id::unique(("tl_audio", k)), Sense::click_and_drag());
            if resp.clicked() || resp.drag_started() {
                acts.push(Act::Select(Sel::Audio(k)));
                if resp.drag_started() {
                    self.drag_orig = (self.proj.audio[k].start, 0.0);
                }
            }
            if let (true, Some(ptr), Some(pr)) = (resp.dragged(), resp.interact_pointer_pos(), ui.input(|i| i.pointer.press_origin())) {
                let ns = self.snap_t(self.drag_orig.0 + (ptr.x - pr.x) / geo.px, geo.px, alt);
                acts.push(Act::Audio(k, ns));
            }
        }
    }
}

fn a_vol(s: &Studio, k: usize) -> f32 {
    s.proj.audio[k].volume.clamp(0.0, 1.5)
}
