//! Bottom panel: Dinoctor-style multi-track timeline with marquee box selection & multi-clip drag.
use crate::app::{fmt_time, Sel, Studio, TimelineView, TrackDensity};
use crate::icons::{self, VecIcon};
use crate::theme::*;
use directr::scene::{Audio, CamKeyframe};
use directr::sfx::SFX_PACK;
use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind};

pub const GUTTER: f32 = 104.0;
const RULER: f32 = 24.0;
pub const GAP: f32 = 3.5;

pub struct ClipHit {
    pub sel: Sel,
    pub rect: Rect,
}

pub enum Act {
    SelectSingle(Sel),
    ToggleSel(Sel),
    Seek(f32),
    MoveScene(usize, usize),
    SceneDur(usize, f32),
    Item(usize, usize, f32, Option<f32>),
    Audio(usize, f32),
}

#[derive(Clone, Copy)]
pub struct Geo {
    pub x0: f32,
    pub px: f32,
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
    pub fn lane_heights(&self) -> (f32, f32, f32) {
        match self.tl_density {
            TrackDensity::Big => (44.0, 22.0, 29.0),
            TrackDensity::Small => (34.0, 19.0, 24.0),
            TrackDensity::Bars => (24.0, 16.0, 20.0),
        }
    }

    pub fn timeline_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("timeline")
            .resizable(true)
            .default_size(318.0)
            .size_range(210.0..=600.0)
            .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::symmetric(10, 6)))
            .show(ui, |ui| {
                self.tl_toolbar(ui);
                ui.add_space(2.0);
                self.tl_body(ui);
            });
    }

    fn tl_toolbar(&mut self, ui: &mut egui::Ui) {
        let kf_count: usize = self.proj.scenes.iter().map(|s| s.keyframes.len()).sum();
        let multi = self.multi_count();
        ui.horizontal(|ui| {
            seg_group(ui, |ui| {
                if seg_tab(ui, "Shots", self.tl_view == TimelineView::Shots) {
                    self.tl_view = TimelineView::Shots;
                }
                if seg_tab(ui, &format!("Keyframes {kf_count}"), self.tl_view == TimelineView::Keyframes) {
                    self.tl_view = TimelineView::Keyframes;
                }
            });

            if chip(ui, "Scene 1", true) {}
            for (icon_v, tip, act_id) in [
                (VecIcon::Split, "Split shot at playhead (S)", 0u8),
                (VecIcon::Duplicate, "Duplicate selected (Ctrl+D)", 1),
                (VecIcon::Trash, "Delete selected (Del)", 2),
                (VecIcon::Keyframe, "Add camera keyframe at playhead", 3),
            ] {
                let (br, bresp) = ui.allocate_exact_size(vec2(26.0, 24.0), Sense::click());
                ui.painter().rect_filled(br, 5.0, if bresp.hovered() { BG3 } else { BG2 });
                icons::paint(ui.painter(), br.center(), 12.5, icon_v, if bresp.hovered() { TEXT } else { MUTED });
                if bresp.on_hover_text(tip).clicked() {
                    match act_id {
                        0 => self.split_at_playhead(),
                        1 => self.duplicate_selected(),
                        2 => self.delete_selected(),
                        _ => {
                            let v = directr::scene::view(&self.proj, self.t);
                            let sc = &mut self.proj.scenes[v.idx];
                            sc.keyframes.push(CamKeyframe { time: v.st, x: 0.0, y: 0.0, zoom: v.z, rotation: sc.camera_rotation });
                            self.tl_view = TimelineView::Keyframes;
                            self.say("Added camera keyframe");
                        }
                    }
                }
            }

            let recording = self.mic.is_some();
            if recording {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
            }
            let rec_lbl = if recording { "■ Stop Rec" } else { "● Rec" };
            let rec_btn = egui::Button::new(RichText::new(rec_lbl).size(12.0).color(if recording { Color32::WHITE } else { DANGER_TEXT }))
                .fill(if recording { DANGER } else { DANGER_FILL })
                .stroke(Stroke::NONE);
            if ui.add(rec_btn).on_hover_text("Record live microphone voiceover onto Voice track").clicked() {
                if let Some(rec) = self.mic.take() {
                    let insert_at = rec.insert_at;
                    self.rec_arm = false;
                    match rec.stop_and_save() {
                        Ok((path, dur)) => {
                            let label = path.file_name().map_or("Mic Voice".into(), |n| n.to_string_lossy().to_string());
                            self.proj.audio.push(Audio {
                                file: path.to_string_lossy().into(),
                                start: insert_at,
                                volume: 1.0,
                                lane: "voice".into(),
                                label,
                                ..Audio::default()
                            });
                            self.sel = Sel::Audio(self.proj.audio.len() - 1);
                            self.say(format!("Recorded voiceover ({dur:.2}s)"));
                        }
                        Err(e) => self.say(format!("Mic error: {e}")),
                    }
                } else {
                    match crate::recorder::MicRecorder::start(self.t) {
                        Ok(rec) => {
                            self.rec_arm = true;
                            self.mic = Some(rec);
                            if self.rec_play && !self.playing {
                                self.toggle_play();
                            }
                            self.say("Recording microphone -> click ■ Stop Rec when finished");
                        }
                        Err(e) => self.say(format!("Mic unavailable: {e}")),
                    }
                }
            }
            if let Some(rec) = &self.mic {
                let lvl = rec.level();
                let (mr, _) = ui.allocate_exact_size(vec2(38.0, 12.0), Sense::hover());
                ui.painter().rect_filled(mr, 4.0, BG0);
                ui.painter().rect_filled(
                    Rect::from_min_size(mr.min, vec2(mr.width() * lvl.max(0.08), mr.height())),
                    4.0,
                    DANGER,
                );
            }
            pro_checkbox(ui, &mut self.rec_play, "Play while rec");

            if soft_button(ui, "+ Sound effect").on_hover_text("Open built-in 46-SFX studio library").clicked() {
                self.sfx_picker_open = !self.sfx_picker_open;
            }
            if soft_button(ui, "Auto-SFX").on_hover_text("Automatically place whooshes & pops on cuts and moves").clicked() {
                self.auto_sfx();
            }

            if multi > 1 {
                ui.label(RichText::new(format!("{multi} selected")).small().strong().color(ACCENT));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if gold_button(ui, "+ Shot", vec2(74.0, 26.0)).on_hover_text("Add a new shot after the current one").clicked() {
                    self.add_scene(Default::default());
                }
                if soft_button(ui, "Fit").clicked() {
                    self.px_per_s = ((ui.ctx().content_rect().width() - GUTTER - 60.0) / self.total().max(0.5)).clamp(15.0, 500.0);
                    self.scroll_x = 0.0;
                }
                let (zr, zresp) = ui.allocate_exact_size(vec2(88.0, 16.0), Sense::click_and_drag());
                let (tl, tr) = (zr.left() + 6.0, zr.right() - 6.0);
                if zresp.dragged() || zresp.clicked() {
                    if let Some(pos) = zresp.interact_pointer_pos() {
                        let f = ((pos.x - tl) / (tr - tl)).clamp(0.0, 1.0);
                        self.px_per_s = 15.0 * (500.0f32 / 15.0).powf(f);
                    }
                }
                let f = ((self.px_per_s / 15.0).ln() / (500.0f32 / 15.0).ln()).clamp(0.0, 1.0);
                let kx = tl + f * (tr - tl);
                let cy = zr.center().y;
                ui.painter().rect_filled(Rect::from_min_max(pos2(tl, cy - 2.0), pos2(tr, cy + 2.0)), 2.0, Color32::from_rgb(42, 42, 52));
                ui.painter().rect_filled(Rect::from_min_max(pos2(tl, cy - 2.0), pos2(kx, cy + 2.0)), 2.0, ACCENT);
                ui.painter().circle_filled(pos2(kx, cy), 4.5, TEXT);

                if chip(ui, "Snap", self.snap) {
                    self.snap = !self.snap;
                }
                seg_group(ui, |ui| {
                    for (d, lbl) in [(TrackDensity::Big, "Big"), (TrackDensity::Small, "Small"), (TrackDensity::Bars, "Bars")] {
                        if seg_tab(ui, lbl, self.tl_density == d) {
                            self.tl_density = d;
                        }
                    }
                });
            });
        });
    }

    fn tl_body(&mut self, ui: &mut egui::Ui) {
        let (full, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let ctx = ui.ctx().clone();
        let total = self.total();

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
        let content_w = total * self.px_per_s + 220.0;
        self.scroll_x = self.scroll_x.clamp(0.0, (content_w - (full.width() - GUTTER)).max(0.0));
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
        painter.rect_filled(full, 0.0, BG0);
        let mut acts: Vec<Act> = vec![];
        let mut hits: Vec<ClipHit> = vec![];

        // ----- timecode box + ruler -----
        let tc_rect = Rect::from_min_size(full.min, vec2(GUTTER - 4.0, RULER));
        painter.rect_filled(tc_rect, 0.0, BG1);
        painter.text(tc_rect.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, fmt_time(self.t), FontId::monospace(12.0), ACCENT);
        painter.text(tc_rect.right_center() - vec2(4.0, 0.0), Align2::RIGHT_CENTER, format!("/ {:.1}s", total), FontId::monospace(10.0), MUTED2);

        let ruler = Rect::from_min_size(clip.min, vec2(clip.width(), RULER));
        painter.rect_filled(ruler, 0.0, BG1);
        let step = [0.2f32, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0].into_iter().find(|s| s * geo.px >= 65.0).unwrap_or(120.0);
        let (t0, t1) = (geo.t(clip.left()).max(0.0), geo.t(clip.right()));
        let mut k = (t0 / step).floor() as i32;
        while (k as f32) * step <= t1 {
            let t = k as f32 * step;
            let x = geo.x(t);
            painter.line_segment([pos2(x, ruler.bottom() - 6.0), pos2(x, ruler.bottom())], Stroke::new(1.0, MUTED2));
            painter.text(pos2(x + 4.0, ruler.top() + 4.0), Align2::LEFT_TOP, format!("{t:.0}s"), FontId::proportional(10.0), MUTED);
            k += 1;
        }
        let rr = ui.interact(ruler, egui::Id::unique("tl_ruler"), Sense::click_and_drag());
        if rr.clicked() || rr.dragged() {
            if let Some(p) = rr.interact_pointer_pos() {
                acts.push(Act::Seek(geo.t(p.x)));
            }
        }

        // ----- tracks -----
        let (scene_h, lane_h, audio_h) = self.lane_heights();
        let tracks = Rect::from_min_max(pos2(full.left(), ruler.bottom() + GAP), full.max);
        let scroll_id = egui::Id::unique("tl_scroll_y");
        let mut sy: f32 = ctx.data(|d| d.get_temp(scroll_id)).unwrap_or(0.0);
        let lanes = self.proj.scenes.iter().map(|s| s.item.len()).max().unwrap_or(1).max(1);
        let content_h = scene_h + GAP * 2.0 + lanes as f32 * lane_h + 3.0 * (audio_h + GAP) + 24.0;
        if ui.rect_contains_pointer(tracks) && !ctx.input(|i| i.modifiers.shift || i.modifiers.command) {
            sy -= ctx.input(|i| i.smooth_scroll_delta.y);
        }
        sy = sy.clamp(0.0, (content_h - tracks.height()).max(0.0));
        ctx.data_mut(|d| d.insert_temp(scroll_id, sy));
        let origin = pos2(tracks.left(), tracks.top() - sy);
        let tp = ui.painter_at(tracks);

        // Register background marquee interaction BEFORE clips so clips sit on top in hit-testing!
        let track_area = tracks.intersect(clip);
        let bg = ui.interact(track_area, egui::Id::unique("tl_bg_marquee"), Sense::click_and_drag());

        let mut y = origin.y;
        let y_shots = y;
        self.tl_scene_track(ui, &tp, geo, y, scene_h, &mut acts, &mut hits);
        y += scene_h + GAP * 2.0;

        let y_layers = y;
        if self.tl_view == TimelineView::Keyframes {
            self.tl_keyframe_lane(ui, &tp, geo, y, lane_h.max(28.0));
            y += lane_h.max(28.0) + GAP;
        } else {
            self.tl_item_lanes(ui, &tp, geo, y, lanes, lane_h, &mut acts, &mut hits);
            y += lanes as f32 * lane_h + GAP;
        }

        let y_voice = y;
        self.tl_audio_lane(ui, &tp, geo, y, audio_h, "voice", "No voiceover yet — import WAV or record in Sound & script", &mut acts, &mut hits);
        y += audio_h + GAP;
        let y_music = y;
        self.tl_audio_lane(ui, &tp, geo, y, audio_h, "music", "No background music yet — Voice tool → Import Music", &mut acts, &mut hits);
        y += audio_h + GAP;
        let y_sounds = y;
        self.tl_audio_lane(ui, &tp, geo, y, audio_h, "sfx", "No sounds yet. Add sound effects with + Sound effect or Auto-SFX →", &mut acts, &mut hits);

        // ----- Marquee Box Selection handling -----
        let shift = ctx.input(|i| i.modifiers.shift);
        if bg.drag_started() {
            self.marquee_start = bg.interact_pointer_pos();
            if shift {
                self.marquee_base_scenes = self.sel_scenes.clone();
                self.marquee_base_items = self.sel_items.clone();
                self.marquee_base_audio = self.sel_audio.clone();
            } else {
                self.marquee_base_scenes.clear();
                self.marquee_base_items.clear();
                self.marquee_base_audio.clear();
                self.sel_scenes.clear();
                self.sel_items.clear();
                self.sel_audio.clear();
                self.sel = Sel::None;
            }
        }
        if bg.dragged() {
            if let Some(p0) = self.marquee_start {
                let p1 = bg.interact_pointer_pos().unwrap_or(p0);
                let mrect = Rect::from_two_pos(p0, p1).intersect(track_area);
                tp.rect_filled(mrect, 2.0, Color32::from_rgba_unmultiplied(251, 191, 36, 28));
                tp.rect_stroke(mrect, 2.0, Stroke::new(1.2, ACCENT), StrokeKind::Inside);

                self.sel_scenes = self.marquee_base_scenes.clone();
                self.sel_items = self.marquee_base_items.clone();
                self.sel_audio = self.marquee_base_audio.clone();
                for h in &hits {
                    if h.rect.intersects(mrect) {
                        match h.sel {
                            Sel::Scene(i) => {
                                self.sel_scenes.insert(i);
                            }
                            Sel::Item(i, j) => {
                                self.sel_items.insert((i, j));
                            }
                            Sel::Audio(k) => {
                                self.sel_audio.insert(k);
                            }
                            Sel::None => {}
                        }
                    }
                }
                self.sel = self
                    .sel_items
                    .iter()
                    .next()
                    .map(|&(i, j)| Sel::Item(i, j))
                    .or_else(|| self.sel_audio.iter().next().map(|&k| Sel::Audio(k)))
                    .or_else(|| self.sel_scenes.iter().next().map(|&i| Sel::Scene(i)))
                    .unwrap_or(Sel::None);
            }
        }
        if bg.drag_stopped() || !ctx.input(|i| i.pointer.any_down()) {
            self.marquee_start = None;
        }
        if bg.clicked() && !shift {
            acts.push(Act::SelectSingle(Sel::Scene(self.cur_scene())));
        }

        // ----- gutter labels -----
        tp.rect_filled(Rect::from_min_max(tracks.min, pos2(tracks.left() + GUTTER - 4.0, tracks.bottom())), 0.0, BG1);
        let lab = |gy: f32, gh: f32, s: &str, col: Color32| {
            tp.text(pos2(tracks.left() + 8.0, gy + gh / 2.0), Align2::LEFT_CENTER, s, FontId::proportional(10.5), col);
        };
        lab(y_shots, scene_h, "SHOTS", MUTED);
        lab(y_layers, if self.tl_view == TimelineView::Keyframes { 28.0 } else { lanes as f32 * lane_h }, if self.tl_view == TimelineView::Keyframes { "KEYFRAMES" } else { "LAYERS" }, MUTED);
        self.audio_gutter(ui, &tp, tracks.left(), y_voice, audio_h, "VOICE", AUDIO_WAVE);
        self.audio_gutter(ui, &tp, tracks.left(), y_music, audio_h, "MUSIC", AUDIO_WAVE);
        self.audio_gutter(ui, &tp, tracks.left(), y_sounds, audio_h, "SOUNDS", ORANGE);

        // ----- gold playhead -----
        let px = geo.x(self.t);
        if px >= clip.left() && px <= clip.right() {
            painter.line_segment([pos2(px, ruler.top()), pos2(px, full.bottom())], Stroke::new(1.5, PLAYHEAD));
            painter.add(egui::Shape::convex_polygon(vec![pos2(px - 6.0, ruler.top()), pos2(px + 6.0, ruler.top()), pos2(px, ruler.top() + 9.0)], PLAYHEAD, Stroke::NONE));
        }

        self.apply_acts(acts);
    }

    fn audio_gutter(&mut self, ui: &mut egui::Ui, tp: &egui::Painter, left: f32, y: f32, h: f32, name: &str, col: Color32) {
        let lane_id = match name {
            "VOICE" => "voice",
            "MUSIC" => "music",
            _ => "sfx",
        };
        tp.text(pos2(left + 8.0, y + h * 0.35), Align2::LEFT_CENTER, name, FontId::proportional(10.0), col);
        let any_muted = self.proj.audio.iter().any(|a| a.lane == lane_id && a.muted);
        let any_solo = self.proj.audio.iter().any(|a| a.lane == lane_id && a.solo);
        for (bi, (lbl, active)) in [("M", any_muted), ("S", any_solo), ("+", false)].iter().enumerate() {
            let br = Rect::from_min_size(pos2(left + 8.0 + bi as f32 * 20.0, y + h * 0.56), vec2(17.0, 14.0));
            let resp = ui.interact(br, egui::Id::unique(("gutter_btn", name, bi)), Sense::click());
            let bg = if *active { GOLD_FILL } else if resp.hovered() { BG3 } else { BG2 };
            tp.rect_filled(br, 3.0, bg);
            if *active {
                tp.rect_stroke(br, 3.0, Stroke::new(1.0, ACCENT), StrokeKind::Inside);
            }
            tp.text(br.center(), Align2::CENTER_CENTER, *lbl, FontId::proportional(9.5), if *active { GOLD_TEXT } else { MUTED });
            if resp.clicked() {
                match bi {
                    0 => {
                        let target = !any_muted;
                        for a in &mut self.proj.audio {
                            if a.lane == lane_id {
                                a.muted = target;
                            }
                        }
                    }
                    1 => {
                        let target = !any_solo;
                        for a in &mut self.proj.audio {
                            if a.lane == lane_id {
                                a.solo = target;
                            }
                        }
                    }
                    _ => {
                        if lane_id == "sfx" {
                            self.sfx_picker_open = true;
                        } else if let Some(f) = rfd::FileDialog::new().add_filter("WAV audio", &["wav"]).pick_file() {
                            let label = f.file_name().map_or(lane_id.into(), |n| n.to_string_lossy().to_string());
                            self.proj.audio.push(Audio { file: f.to_string_lossy().into(), start: self.t, volume: if lane_id == "music" { 0.35 } else { 1.0 }, lane: lane_id.into(), label, ..Audio::default() });
                        }
                    }
                }
            }
        }
    }

    fn apply_acts(&mut self, acts: Vec<Act>) {
        for a in acts {
            match a {
                Act::SelectSingle(s) => self.select_single(s),
                Act::ToggleSel(s) => {
                    match s {
                        Sel::Scene(i) => {
                            if !self.sel_scenes.remove(&i) {
                                self.sel_scenes.insert(i);
                            }
                        }
                        Sel::Item(i, j) => {
                            if !self.sel_items.remove(&(i, j)) {
                                self.sel_items.insert((i, j));
                            }
                        }
                        Sel::Audio(k) => {
                            if !self.sel_audio.remove(&k) {
                                self.sel_audio.insert(k);
                            }
                        }
                        Sel::None => {}
                    }
                    self.sel = s;
                }
                Act::Seek(t) => self.seek(t),
                Act::MoveScene(i, new) => {
                    let s = self.proj.scenes.remove(i);
                    self.proj.scenes.insert(new, s);
                    self.select_single(Sel::Scene(new));
                }
                Act::SceneDur(i, d) => self.proj.scenes[i].duration = d.max(0.2),
                Act::Item(i, j, start, end) => {
                    if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                        let it = &mut self.proj.scenes[i].item[j];
                        it.start = start;
                        it.end = end;
                    }
                }
                Act::Audio(k, start) => {
                    if k < self.proj.audio.len() {
                        self.proj.audio[k].start = start.max(0.0);
                    }
                }
            }
        }
    }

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

    pub fn sfx_picker_window(&mut self, ctx: &egui::Context) {
        if !self.sfx_picker_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Sound Effects Studio Pack (46 Built-in Foley, Transitions & Stings)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(540.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("Insert at playhead ({})", fmt_time(self.t))).color(MUTED));
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    egui::Grid::new("sfx_grid").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                        for (idx, s) in SFX_PACK.iter().enumerate() {
                            Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER)).corner_radius(7.0).inner_margin(8.0).show(ui, |ui| {
                                ui.set_width(240.0);
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(s.name).strong().color(TEXT));
                                        ui.label(RichText::new(format!("{} · {:.2}s", s.category, s.duration)).small().color(MUTED));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if gold_button(ui, "+ Add", vec2(52.0, 24.0)).clicked() {
                                            self.proj.audio.push(Audio {
                                                lane: "sfx".into(),
                                                sfx: s.id.into(),
                                                label: format!("Manual: {}", s.name),
                                                start: self.t,
                                                volume: 0.85,
                                                ..Audio::default()
                                            });
                                            self.select_single(Sel::Audio(self.proj.audio.len() - 1));
                                            self.say(format!("Added {}", s.name));
                                        }
                                        if ui.button("▶").on_hover_text("Preview sound").clicked() {
                                            self.player.preview_sfx(s.id);
                                        }
                                    });
                                });
                            });
                            if idx % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                });
            });
        self.sfx_picker_open &= open;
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
        c.gamma_multiply(0.76)
    }
}
