//! Center panel: video viewer with on-canvas move handles, plus transport controls.
use crate::app::{fmt_time, Sel, Studio};
use crate::theme::*;
use directr::scene::{item_pos, view};
use eframe::egui::{self, pos2, vec2, Color32, Frame, Margin, Rect, RichText, Sense, Stroke};

impl Studio {
    pub fn preview_panel(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().frame(Frame::new().fill(BG0)).show(ui, |ui| {
            egui::Panel::bottom("transport").exact_size(44.0).frame(Frame::new().fill(BG1).inner_margin(Margin::symmetric(14, 6))).show(ui, |ui| {
                self.transport(ui);
            });
            let avail = ui.available_rect_before_wrap().shrink(14.0);
            let aspect = self.proj.video.width.max(1) as f32 / self.proj.video.height.max(1) as f32;
            let size = if avail.width() / avail.height() > aspect { vec2(avail.height() * aspect, avail.height()) } else { vec2(avail.width(), avail.width() / aspect) };
            let rect = Rect::from_center_size(avail.center(), size.max(vec2(10.0, 10.0)));
            let tex = self.preview_texture(ui.ctx());
            ui.painter().rect_filled(rect.expand(1.0), 2.0, BG3);
            ui.painter().image(tex, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            self.gizmos(ui, rect);
        });
    }

    /// Screen position of an item handle, following the camera.
    fn handle_pos(&self, rect: Rect, scene: usize, j: usize) -> egui::Pos2 {
        let v = view(&self.proj, self.t);
        let (w, h) = (self.proj.video.width as f32, self.proj.video.height as f32);
        let sc = &self.proj.scenes[scene];
        let (x, y) = item_pos(sc, &sc.item[j], v.st, w, h);
        let (fx, fy) = (((x - v.cx) * v.z + w / 2.0) / w, ((y - v.cy) * v.z + h / 2.0) / h);
        rect.min + vec2(fx * rect.width(), fy * rect.height())
    }

    fn gizmos(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let v = view(&self.proj, self.t);
        let resp = ui.interact(rect, egui::Id::unique("preview_surface"), Sense::click_and_drag());
        let n = self.proj.scenes[v.idx].item.len();
        let handles: Vec<(usize, egui::Pos2)> = (0..n)
            .filter(|&j| {
                let it = &self.proj.scenes[v.idx].item[j];
                v.st >= it.start && it.end.is_none_or(|e| it.to.is_some() || v.st < e)
            })
            .map(|j| (j, self.handle_pos(rect, v.idx, j)))
            .collect();
        let nearest = |p: egui::Pos2| handles.iter().filter(|(_, hp)| hp.distance(p) < 36.0).min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).map(|h| h.0);
        if (resp.clicked() || resp.drag_started()) && !ui.ctx().input(|i| i.modifiers.alt) {
            if let Some(p) = resp.interact_pointer_pos() {
                self.sel = nearest(p).map_or(Sel::Scene(v.idx), |j| Sel::Item(v.idx, j));
            }
        }
        if resp.dragged() {
            if let Sel::Item(i, j) = self.sel {
                if i == v.idx && j < n {
                    let d = resp.drag_delta();
                    let it = &mut self.proj.scenes[i].item[j];
                    it.at[0] = (it.at[0] + d.x / rect.width() / v.z).clamp(-0.2, 1.2);
                    it.at[1] = (it.at[1] + d.y / rect.height() / v.z).clamp(-0.2, 1.2);
                }
            }
        }
        let painter = ui.painter_at(rect);
        for (j, p) in handles {
            let selected = self.sel == Sel::Item(v.idx, j);
            if selected {
                painter.circle_stroke(p, 11.0, Stroke::new(2.0, ACCENT));
                painter.line_segment([p - vec2(17.0, 0.0), p + vec2(17.0, 0.0)], Stroke::new(1.0, ACCENT));
                painter.line_segment([p - vec2(0.0, 17.0), p + vec2(0.0, 17.0)], Stroke::new(1.0, ACCENT));
            } else if resp.hovered() {
                painter.circle_filled(p, 3.5, Color32::from_white_alpha(150));
            }
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if self.sel == Sel::None { egui::CursorIcon::Default } else { egui::CursorIcon::Grab });
        }
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.label(RichText::new(format!("{} / {}", fmt_time(self.t), fmt_time(self.total()))).monospace().color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.toggle_value(&mut self.looping, "Loop");
                ui.label(RichText::new(format!("{}×{}  {}fps", self.proj.video.width, self.proj.video.height, self.proj.video.fps)).small().color(MUTED));
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    ui.horizontal(|ui| {
                        if icon_button(ui, Icon::Prev, false).on_hover_text("Start (Home)").clicked() {
                            self.seek(0.0);
                        }
                        let (icon, tip) = if self.playing { (Icon::Pause, "Pause (Space)") } else { (Icon::Play, "Play (Space)") };
                        if icon_button(ui, icon, true).on_hover_text(tip).clicked() {
                            self.toggle_play();
                        }
                        if icon_button(ui, Icon::Next, false).on_hover_text("End (End)").clicked() {
                            self.seek(self.total());
                        }
                    });
                });
            });
        });
    }
}
