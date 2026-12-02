//! Timeline track rows: Shots, Keyframes, Item layers, and Voice/Music/Sounds lanes with multi-select & multi-drag.
use crate::app::{PropTarget, Sel, Studio};
use crate::theme::*;
use crate::timeline::*;
use crate::wave;
use directr::scene::render;
use directr::styles::CAMERA_PRESETS;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Rect, Sense, Stroke, StrokeKind, TextureOptions};

const H: f32 = 7.0;

impl Studio {
    /// Incremental deferred thumbnail renderer (max 1 thumbnail per frame, skipped during drag/play).
    fn refresh_thumbs(&mut self, ctx: &egui::Context) {
        let n = self.proj.scenes.len();
        if self.playing || ctx.input(|i| i.pointer.any_down()) || n == 0 {
            return;
        }
        if self.thumbs.len() != n {
            self.thumbs.resize_with(n, || None);
            self.thumb_ver = u64::MAX;
            self.thumb_cursor = 0;
        }
        if self.thumb_ver == self.version {
            return;
        }
        let idx = self.thumb_cursor.min(n - 1);
        let (vw, vh) = (self.proj.video.width.max(1), self.proj.video.height.max(1));
        let mut pp = self.proj.clone();
        pp.video.width = 96;
        pp.video.height = (96 * vh / vw).max(1);
        let off: f32 = self.proj.scenes.iter().take(idx).map(|s| s.duration).sum();
        let cv = render(&pp, off + self.proj.scenes[idx].duration * 0.45);
        let img = egui::ColorImage::from_rgb([cv.w, cv.h], &cv.rgb());
        self.thumbs[idx] = Some(ctx.load_texture(format!("thumb{idx}"), img, TextureOptions::LINEAR));
        self.thumb_cursor = idx + 1;
        if self.thumb_cursor >= n {
            self.thumb_ver = self.version;
            self.thumb_cursor = 0;
        } else {
            ctx.request_repaint();
        }
    }

    fn snapshot_multi_origins(&mut self) {
        self.multi_item_orig.clear();
        for &(i, j) in &self.sel_items {
            if let Some(sc) = self.proj.scenes.get(i) {
                if let Some(it) = sc.item.get(j) {
                    let dur = sc.duration;
                    let start = it.start.min(dur);
                    let end = it.end.map(|e| e.clamp(start + 0.05, dur.max(start + 0.05)));
                    self.multi_item_orig.push((i, j, start, end));
                }
            }
        }
        self.multi_audio_orig.clear();
        for &k in &self.sel_audio {
            if let Some(a) = self.proj.audio.get(k) {
                self.multi_audio_orig.push((k, a.start));
            }
        }
    }

    pub(crate) fn tl_scene_track(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, h: f32, acts: &mut Vec<Act>, hits: &mut Vec<ClipHit>) {
        self.refresh_thumbs(ui.ctx());
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        let aspect = self.proj.video.width as f32 / self.proj.video.height.max(1) as f32;
        let (alt, shift) = ui.ctx().input(|i| (i.modifiers.alt, i.modifiers.shift));
        let mut drop_at: Option<f32> = None;
        let mut off = 0.0f32;
        for i in 0..self.proj.scenes.len() {
            let dur = self.proj.scenes[i].duration;
            let cam_id = self.proj.scenes[i].camera.clone();
            let cam_name = CAMERA_PRESETS.iter().find(|c| c.id == cam_id).map_or(cam_id.as_str(), |c| c.name);
            let transition = self.proj.scenes[i].transition.clone();
            let r = Rect::from_min_max(pos2(geo.x(off) + 1.5, y), pos2(geo.x(off + dur) - 1.5, y + h));
            if clip_visible(&geo, r) {
                hits.push(ClipHit { sel: Sel::Scene(i), rect: r });
                let selected = self.is_scene_selected(i);
                cp.rect_filled(r, 6.0, dim(SCENE_COL, selected));
                if let Some(Some(tex)) = self.thumbs.get(i) {
                    let tw = h * aspect;
                    let tiles = ((r.width() / tw).ceil() as usize).min(60);
                    for k in 0..tiles {
                        let x = r.left() + k as f32 * tw;
                        let tr = Rect::from_min_max(pos2(x, r.top() + 1.0), pos2((x + tw).min(r.right() - 1.0), r.bottom() - 1.0));
                        if tr.width() > 2.0 && clip_visible(&geo, tr) {
                            let u = tr.width() / tw;
                            cp.image(tex.id(), tr, Rect::from_min_max(pos2(0.0, 0.0), pos2(u, 1.0)), Color32::from_white_alpha(if selected { 225 } else { 145 }));
                        }
                    }
                }
                let label = format!("{} {cam_name} · {:.1}s", i + 1, dur);
                let lr = Rect::from_min_size(r.min + vec2(4.0, 4.0), vec2((label.len() as f32 * 6.0 + 10.0).min(r.width() - 8.0), 16.0)).intersect(r);
                cp.rect_filled(lr, 4.0, Color32::from_black_alpha(175));
                cp.with_clip_rect(lr).text(lr.left_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(10.5), TEXT);
                if i > 0 && transition != "cut" {
                    cp.circle_filled(pos2(r.left(), r.center().y), 5.5, ACCENT);
                }
                if selected {
                    cp.rect_stroke(r, 6.0, Stroke::new(1.8, ACCENT), StrokeKind::Inside);
                }
            }
            let body = Rect::from_min_max(r.min, pos2(r.right() - H, r.bottom())).intersect(geo.clip);
            let resp = ui.interact(body, egui::Id::unique(("tl_scene", i)), Sense::click_and_drag());
            if resp.drag_started() {
                acts.push(Act::SelectSingle(Sel::Scene(i)));
            }
            if resp.clicked() {
                acts.push(if shift { Act::ToggleSel(Sel::Scene(i)) } else { Act::SelectSingle(Sel::Scene(i)) });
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
            let edge_h = ui.interact(Rect::from_min_max(pos2(r.right() - H, r.top()), pos2(r.right() + 2.0, r.bottom())).intersect(geo.clip), egui::Id::unique(("tl_scene_edge", i)), Sense::drag());
            edge_cursor(ui, &edge_h);
            if edge_h.dragged() {
                if let Some(ptr) = edge_h.interact_pointer_pos() {
                    acts.push(Act::SceneDur(i, self.snap_t(geo.t(ptr.x), geo.px, alt) - off));
                }
            }
            off += dur;
        }
        if let Some(t) = drop_at {
            let x = geo.x(t);
            cp.line_segment([pos2(x, y - 3.0), pos2(x, y + h + 3.0)], Stroke::new(3.0, ACCENT));
        }
    }

    fn drop_slot(&self, dragged: usize, t: f32) -> (usize, f32) {
        let mut off = 0.0;
        let mut others = vec![];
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

    pub(crate) fn tl_keyframe_lane(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, h: f32) {
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        cp.rect_filled(Rect::from_min_max(pos2(geo.clip.left(), y), pos2(geo.clip.right(), y + h)), 0.0, BG1.gamma_multiply(0.55));
        let mut off = 0.0;
        for i in 0..self.proj.scenes.len() {
            let dur = self.proj.scenes[i].duration;
            let kfs = self.proj.scenes[i].keyframes.clone();
            for (ki, kf) in kfs.iter().enumerate() {
                let kx = geo.x(off + kf.time);
                let ky = y + h * 0.5;
                let pts = vec![pos2(kx, ky - 7.0), pos2(kx + 7.0, ky), pos2(kx, ky + 7.0), pos2(kx - 7.0, ky)];
                cp.add(egui::Shape::convex_polygon(pts, ACCENT, Stroke::new(1.0, Color32::WHITE)));
                let kr = Rect::from_center_size(pos2(kx, ky), vec2(16.0, 16.0));
                let resp = ui.interact(kr, egui::Id::unique(("kf", i, ki)), Sense::click_and_drag());
                if resp.clicked() {
                    self.seek(off + kf.time);
                    self.prop_target = PropTarget::Camera;
                }
                if resp.dragged() {
                    if let Some(ptr) = resp.interact_pointer_pos() {
                        self.proj.scenes[i].keyframes[ki].time = (geo.t(ptr.x) - off).clamp(0.0, dur);
                    }
                }
            }
            off += dur;
        }
    }

    pub(crate) fn tl_item_lanes(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, lanes: usize, lane_h: f32, acts: &mut Vec<Act>, hits: &mut Vec<ClipHit>) {
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        let (alt, shift) = ui.ctx().input(|i| (i.modifiers.alt, i.modifiers.shift));
        for l in 0..lanes {
            let r = Rect::from_min_max(pos2(geo.clip.left(), y + l as f32 * lane_h), pos2(geo.clip.right(), y + (l + 1) as f32 * lane_h));
            if l % 2 == 0 {
                cp.rect_filled(r, 0.0, BG1.gamma_multiply(0.50));
            }
        }
        let mut off = 0.0f32;
        for i in 0..self.proj.scenes.len() {
            let dur = self.proj.scenes[i].duration;
            for j in 0..self.proj.scenes[i].item.len() {
                let it = &self.proj.scenes[i].item[j];
                let (start, end) = (it.start.min(dur), it.end.unwrap_or(dur).clamp(it.start + 0.05, dur.max(it.start + 0.05)));
                let (has_end, kind) = (it.end.is_some(), it.kind.clone());
                let mut label = it.display_name(j);
                if it.action != "none" && !it.action.is_empty() {
                    label = format!("{label} · {}", it.action);
                }
                let r = Rect::from_min_max(pos2(geo.x(off + start), y + j as f32 * lane_h + 2.0), pos2(geo.x(off + end), y + (j + 1) as f32 * lane_h - 2.0));
                if !clip_visible(&geo, r) {
                    continue;
                }
                hits.push(ClipHit { sel: Sel::Item(i, j), rect: r });
                let selected = self.is_item_selected(i, j);
                let base_c = item_color(&kind);
                cp.rect_filled(r, 4.0, dim(base_c.gamma_multiply(0.45), selected));
                let stripe = Rect::from_min_max(r.min, pos2((r.left() + 3.5).min(r.right()), r.bottom()));
                cp.rect_filled(stripe, 2.0, base_c);
                cp.with_clip_rect(r.intersect(geo.clip)).text(r.left_center() + vec2(9.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(10.5), TEXT);
                if selected {
                    cp.rect_stroke(r, 4.0, Stroke::new(1.4, ACCENT), StrokeKind::Inside);
                }

                let body = Rect::from_min_max(pos2(r.left() + H, r.top()), pos2(r.right() - H, r.bottom())).intersect(geo.clip);
                let resp = ui.interact(body, egui::Id::unique(("tl_item", i, j)), Sense::click_and_drag());
                let orig = (start, end);
                if resp.clicked() {
                    acts.push(if shift { Act::ToggleSel(Sel::Item(i, j)) } else { Act::SelectSingle(Sel::Item(i, j)) });
                    self.prop_target = PropTarget::Layer;
                }
                if resp.drag_started() {
                    if !self.is_item_selected(i, j) {
                        self.select_single(Sel::Item(i, j));
                    }
                    self.prop_target = PropTarget::Layer;
                    self.drag_orig = orig;
                    self.snapshot_multi_origins();
                }
                let press = ui.input(|i| i.pointer.press_origin());
                if resp.dragged() {
                    if let (Some(ptr), Some(pr)) = (resp.interact_pointer_pos(), press) {
                        let (os, _) = self.drag_orig;
                        let raw_dt = (ptr.x - pr.x) / geo.px;
                        let snapped_s = self.snap_t(off + os + raw_dt, geo.px, alt) - off;
                        let dt = snapped_s - os;
                        if self.multi_item_orig.len() + self.multi_audio_orig.len() > 1 {
                            for &(si, sj, mos, moe) in &self.multi_item_orig {
                                let sdur = self.proj.scenes[si].duration;
                                let span = moe.unwrap_or(sdur) - mos;
                                let ns = (mos + dt).clamp(0.0, (sdur - span).max(0.0));
                                acts.push(Act::Item(si, sj, ns, moe.map(|_| ns + span)));
                            }
                            for &(ak, a_orig) in &self.multi_audio_orig {
                                acts.push(Act::Audio(ak, (a_orig + dt).max(0.0)));
                            }
                        } else {
                            let oe = orig.1;
                            let ns = (os + dt).clamp(0.0, (dur - (oe - os)).max(0.0));
                            acts.push(Act::Item(i, j, ns, has_end.then_some(ns + (oe - os))));
                        }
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

    pub(crate) fn tl_audio_lane(&mut self, ui: &mut egui::Ui, p: &Painter, geo: Geo, y: f32, h: f32, lane_id: &str, empty_hint: &str, acts: &mut Vec<Act>, hits: &mut Vec<ClipHit>) {
        let cp = p.with_clip_rect(geo.clip.intersect(p.clip_rect()));
        let (alt, shift) = ui.ctx().input(|i| (i.modifiers.alt, i.modifiers.shift));
        cp.rect_filled(Rect::from_min_max(pos2(geo.clip.left(), y), pos2(geo.clip.right(), y + h)), 3.0, BG1.gamma_multiply(0.38));

        let matching: Vec<usize> = self.proj.audio.iter().enumerate().filter(|(_, a)| a.lane == lane_id).map(|(k, _)| k).collect();
        if matching.is_empty() {
            let hint_col = if lane_id == "sfx" { ORANGE } else { MUTED2 };
            cp.text(pos2(geo.clip.left() + 12.0, y + h / 2.0), Align2::LEFT_CENTER, empty_hint, FontId::proportional(10.5), hint_col);
            return;
        }
        for k in matching {
            let a = &self.proj.audio[k];
            let w = wave::get_audio(&a.file, &a.sfx);
            let dur = w.as_ref().map_or(0.5, |w| w.dur).max(0.25);
            let r = Rect::from_min_max(pos2(geo.x(a.start), y + 2.0), pos2(geo.x(a.start + dur).max(geo.x(a.start) + 26.0), y + h - 2.0));
            if !clip_visible(&geo, r) {
                continue;
            }
            hits.push(ClipHit { sel: Sel::Audio(k), rect: r });
            let selected = self.is_audio_selected(k);
            let base_col = if a.muted { BG3 } else { AUDIO_CLIP };
            cp.rect_filled(r, 5.0, dim(base_col, selected));
            if let Some(w) = &w {
                let (x0, x1) = (r.left().max(geo.clip.left()), r.right().min(geo.clip.right()));
                let mut x = x0;
                while x < x1 {
                    let idx = (((x - r.left()) / r.width()) * w.peaks.len() as f32) as usize;
                    let amp = w.peaks.get(idx.min(w.peaks.len() - 1)).copied().unwrap_or(0.0) * a_vol(self, k);
                    let hh = (amp * h * 0.42).max(0.5);
                    cp.line_segment([pos2(x, r.center().y - hh), pos2(x, r.center().y + hh)], Stroke::new(1.5, dim(AUDIO_WAVE, selected)));
                    x += 2.0;
                }
            }
            let name = if !a.label.is_empty() {
                a.label.clone()
            } else if !a.sfx.is_empty() {
                a.sfx.clone()
            } else {
                std::path::Path::new(&a.file).file_name().map_or("audio".into(), |f| f.to_string_lossy().to_string())
            };
            cp.with_clip_rect(r.intersect(geo.clip)).text(r.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, name, FontId::proportional(10.0), AUDIO_LABEL);
            if selected {
                cp.rect_stroke(r, 5.0, Stroke::new(1.4, ACCENT), StrokeKind::Inside);
            }
            let resp = ui.interact(r.intersect(geo.clip), egui::Id::unique(("tl_audio", k)), Sense::click_and_drag());
            if resp.clicked() {
                acts.push(if shift { Act::ToggleSel(Sel::Audio(k)) } else { Act::SelectSingle(Sel::Audio(k)) });
                self.prop_target = PropTarget::Layer;
            }
            if resp.drag_started() {
                if !self.is_audio_selected(k) {
                    self.select_single(Sel::Audio(k));
                }
                self.prop_target = PropTarget::Layer;
                self.drag_orig = (self.proj.audio[k].start, 0.0);
                self.snapshot_multi_origins();
            }
            if let (true, Some(ptr), Some(pr)) = (resp.dragged(), resp.interact_pointer_pos(), ui.input(|i| i.pointer.press_origin())) {
                let raw_dt = (ptr.x - pr.x) / geo.px;
                let ns = self.snap_t(self.drag_orig.0 + raw_dt, geo.px, alt);
                let dt = ns - self.drag_orig.0;
                if self.multi_item_orig.len() + self.multi_audio_orig.len() > 1 {
                    for &(si, sj, mos, moe) in &self.multi_item_orig {
                        let sdur = self.proj.scenes[si].duration;
                        let span = moe.unwrap_or(sdur) - mos;
                        let nsi = (mos + dt).clamp(0.0, (sdur - span).max(0.0));
                        acts.push(Act::Item(si, sj, nsi, moe.map(|_| nsi + span)));
                    }
                    for &(ak, a_orig) in &self.multi_audio_orig {
                        acts.push(Act::Audio(ak, (a_orig + dt).max(0.0)));
                    }
                } else {
                    acts.push(Act::Audio(k, ns));
                }
            }
        }
    }
}

fn a_vol(s: &Studio, k: usize) -> f32 {
    s.proj.audio[k].volume.clamp(0.0, 1.5)
}
