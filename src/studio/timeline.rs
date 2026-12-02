//! Bottom panel: ruler, scene track, item layers, audio tracks, playhead.
use crate::app::{fmt_time, Sel, Studio};
use crate::theme::*;
use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, FontId, Frame, Margin, Rect, Sense, Stroke, StrokeKind};

pub const GUTTER: f32 = 84.0;
const RULER: f32 = 26.0;
pub const SCENE_H: f32 = 46.0;
pub const LANE_H: f32 = 24.0;
pub const AUDIO_H: f32 = 36.0;
pub const GAP: f32 = 5.0;

/// Edits collected while drawing and applied afterwards (avoids borrow fights).
pub enum Act {
    Select(Sel),
    Seek(f32),
    MoveScene(usize, usize),
    SceneDur(usize, f32),
    Item(usize, usize, f32, Option<f32>),
    Audio(usize, f32),
}

/// Time <-> x mapping for the visible timeline.
#[derive(Clone, Copy)]
pub struct Geo {
    pub x0: f32, // x of t = 0
    pub px: f32, // pixels per second
    pub clip: Rect,
}
impl Geo {
    pub fn x(&self, t: f32) -> f32 {
        self.x0 + t * self.px
    }
    pub fn t(&self, x: f32) -> f32 {
        (x - self.x0) / self.px
    }
}

impl Studio {
    pub fn timeline_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("timeline")
            .resizable(true)
            .default_size(300.0)
            .size_range(190.0..=620.0)
            .frame(Frame::new().fill(BG0).inner_margin(Margin::symmetric(10, 6)))
            .show(ui, |ui| {
                self.tl_toolbar(ui);
                self.tl_body(ui);
            });
    }

    fn tl_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Split").on_hover_text("Cut the scene at the playhead (S)").clicked() {
                self.split_at_playhead();
            }
            if ui.button("Duplicate").on_hover_text("Ctrl+D").clicked() {
                self.duplicate_selected();
            }
            if ui.button("Delete").on_hover_text("Del").clicked() {
                self.delete_selected();
            }
            if ui.button("+ Scene").on_hover_text("Add an empty scene after the selection").clicked() {
                self.add_scene(Default::default());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Fit").clicked() {
                    self.px_per_s = ((ui.ctx().content_rect().width() - GUTTER - 60.0) / self.total().max(0.5)).clamp(15.0, 500.0);
                    self.scroll_x = 0.0;
                }
                ui.add(egui::Slider::new(&mut self.px_per_s, 15.0..=500.0).logarithmic(true).show_value(false));
                ui.label(egui::RichText::new("Zoom").small().color(MUTED));
                ui.toggle_value(&mut self.snap, "Snap").on_hover_text("Snap to 0.1 s, the playhead and scene edges (hold Alt to bypass)");
            });
        });
    }

    fn tl_body(&mut self, ui: &mut egui::Ui) {
        let (full, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let ctx = ui.ctx().clone();
        let total = self.total();

        // zoom (Ctrl+wheel / pinch) and horizontal scroll (Shift+wheel / trackpad)
        if ui.rect_contains_pointer(full) {
            let (zoom, scroll, shift) = ctx.input(|i| (i.zoom_delta(), i.smooth_scroll_delta, i.modifiers.shift));
            if zoom != 1.0 {
                let anchor = ctx.pointer_hover_pos().map_or(full.center().x, |p| p.x);
                let t_anchor = (anchor - (full.left() + GUTTER - self.scroll_x)) / self.px_per_s;
                self.px_per_s = (self.px_per_s * zoom).clamp(15.0, 500.0);
                self.scroll_x = t_anchor * self.px_per_s - (anchor - full.left() - GUTTER);
            }
            self.scroll_x -= scroll.x + if shift { scroll.y } else { 0.0 };
        }
        let content_w = total * self.px_per_s + 200.0;
        self.scroll_x = self.scroll_x.clamp(0.0, (content_w - (full.width() - GUTTER)).max(0.0));
        // follow the playhead while playing
        if self.playing {
            let px = self.t * self.px_per_s;
            let view_w = full.width() - GUTTER;
            if px - self.scroll_x > view_w - 30.0 || px < self.scroll_x {
                self.scroll_x = (px - 40.0).max(0.0);
            }
        }

        let clip = Rect::from_min_max(pos2(full.left() + GUTTER, full.top()), full.max);
        let geo = Geo { x0: full.left() + GUTTER - self.scroll_x, px: self.px_per_s, clip };
        let painter = ui.painter_at(full);
        let mut acts: Vec<Act> = vec![];

        // ----- ruler -----
        let ruler = Rect::from_min_size(clip.min, vec2(clip.width(), RULER));
        painter.rect_filled(ruler, 0.0, BG1);
        let step = [0.1f32, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0].into_iter().find(|s| s * geo.px >= 70.0).unwrap_or(120.0);
        let (t0, t1) = (geo.t(clip.left()).max(0.0), geo.t(clip.right()));
        let mut k = (t0 / step).floor() as i32;
        while (k as f32) * step <= t1 {
            let t = k as f32 * step;
            let x = geo.x(t);
            painter.line_segment([pos2(x, ruler.bottom() - 7.0), pos2(x, ruler.bottom())], Stroke::new(1.0, MUTED));
            painter.text(pos2(x + 4.0, ruler.top() + 4.0), Align2::LEFT_TOP, fmt_time(t).trim_end_matches(|c| c != ':' && false).to_string(), FontId::proportional(10.5), MUTED);
            k += 1;
        }
        let rr = ui.interact(ruler, egui::Id::unique("tl_ruler"), Sense::click_and_drag());
        if rr.clicked() || rr.dragged() {
            if let Some(p) = rr.interact_pointer_pos() {
                acts.push(Act::Seek(geo.t(p.x)));
            }
        }

        // ----- tracks -----
        let tracks = Rect::from_min_max(pos2(full.left(), ruler.bottom() + GAP), full.max);
        let scroll_id = egui::Id::unique("tl_scroll_y");
        let mut sy: f32 = ctx.data(|d| d.get_temp(scroll_id)).unwrap_or(0.0);
        let lanes = self.proj.scenes.iter().map(|s| s.item.len()).max().unwrap_or(0).max(1);
        let content_h = SCENE_H + GAP * 3.0 + lanes as f32 * LANE_H + self.proj.audio.len().max(1) as f32 * (AUDIO_H + 3.0) + 20.0;
        if ui.rect_contains_pointer(tracks) && !ctx.input(|i| i.modifiers.shift || i.modifiers.command) {
            sy -= ctx.input(|i| i.smooth_scroll_delta.y);
        }
        sy = sy.clamp(0.0, (content_h - tracks.height()).max(0.0));
        ctx.data_mut(|d| d.insert_temp(scroll_id, sy));
        let origin = pos2(tracks.left(), tracks.top() - sy);
        let tp = ui.painter_at(tracks);
        let mut y = origin.y;

        self.tl_scene_track(ui, &tp, geo, y, &mut acts);
        y += SCENE_H + GAP * 2.0;
        self.tl_item_lanes(ui, &tp, geo, y, lanes, &mut acts);
        y += lanes as f32 * LANE_H + GAP;
        self.tl_audio_tracks(ui, &tp, geo, y, &mut acts);

        // empty-area click deselects
        let bg = ui.interact(tracks.intersect(clip), egui::Id::unique("tl_bg"), Sense::click());
        if bg.clicked() {
            acts.push(Act::Select(Sel::None));
        }

        // ----- gutter labels -----
        tp.rect_filled(Rect::from_min_max(tracks.min, pos2(tracks.left() + GUTTER - 4.0, tracks.bottom())), 0.0, BG0);
        let lab = |y: f32, h: f32, s: &str| tp.text(pos2(tracks.left() + 6.0, y + h / 2.0), Align2::LEFT_CENTER, s, FontId::proportional(11.5), MUTED);
        lab(origin.y, SCENE_H, "Scenes");
        let ly = origin.y + SCENE_H + GAP * 2.0;
        lab(ly, lanes as f32 * LANE_H, "Layers");
        lab(ly + lanes as f32 * LANE_H + GAP, AUDIO_H, "Audio");

        // ----- playhead -----
        let px = geo.x(self.t);
        if px >= clip.left() && px <= clip.right() {
            painter.line_segment([pos2(px, ruler.top()), pos2(px, full.bottom())], Stroke::new(1.5, PLAYHEAD));
            painter.add(egui::Shape::convex_polygon(vec![pos2(px - 6.0, ruler.top()), pos2(px + 6.0, ruler.top()), pos2(px, ruler.top() + 10.0)], PLAYHEAD, Stroke::NONE));
        }
        painter.rect_stroke(full, 0.0, Stroke::NONE, StrokeKind::Inside);

        self.apply_acts(acts);
    }

    fn apply_acts(&mut self, acts: Vec<Act>) {
        for a in acts {
            match a {
                Act::Select(s) => self.sel = s,
                Act::Seek(t) => self.seek(t),
                Act::MoveScene(i, new) => {
                    let s = self.proj.scenes.remove(i);
                    self.proj.scenes.insert(new, s);
                    self.sel = Sel::Scene(new);
                }
                Act::SceneDur(i, d) => self.proj.scenes[i].duration = d.max(0.2),
                Act::Item(i, j, start, end) => {
                    let it = &mut self.proj.scenes[i].item[j];
                    it.start = start;
                    it.end = end;
                }
                Act::Audio(k, start) => self.proj.audio[k].start = start.max(0.0),
            }
        }
    }

    /// Snap an absolute time to 0.1 s, the playhead or a scene edge.
    pub fn snap_t(&self, t: f32, px: f32, alt: bool) -> f32 {
        if !self.snap || alt {
            return t;
        }
        let mut edges = vec![self.t];
        let mut o = 0.0;
        for s in &self.proj.scenes {
            edges.push(o);
            o += s.duration;
            edges.push(o);
        }
        edges.into_iter().find(|e| (e - t).abs() * px < 7.0).unwrap_or((t * 10.0).round() / 10.0)
    }
}

pub fn clip_visible(geo: &Geo, r: Rect) -> bool {
    r.right() > geo.clip.left() && r.left() < geo.clip.right()
}

pub fn edge_cursor(ui: &egui::Ui, resp: &egui::Response) {
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
}

pub fn dim(c: Color32, sel: bool) -> Color32 {
    if sel {
        c
    } else {
        c.gamma_multiply(0.72)
    }
}
