//! Center stage: video canvas, interactive layer/light/path gizmos, Dinoctor transport & status bar.
use crate::app::{LeftView, PropTarget, Sel, Studio};
use crate::icons::{self, VecIcon};
use crate::theme::*;
use directr::scene::{item_pos, view};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind};

impl Studio {
    pub fn preview_panel(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_STAGE))
            .show(ui, |ui| {
                // Bottom transport + status rows (Dinoctor order)
                egui::Panel::bottom("transport_bar")
                    .exact_size(74.0)
                    .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::symmetric(14, 6)))
                    .show(ui, |ui| {
                        self.transport_row(ui);
                        ui.add_space(2.0);
                        self.status_row(ui);
                    });

                let stage_rect = ui.available_rect_before_wrap();
                paint_stage_grid(ui.painter(), stage_rect);

                let avail = stage_rect.shrink(14.0);
                let aspect = self.proj.video.width.max(1) as f32 / self.proj.video.height.max(1) as f32;
                let size = if avail.width() / avail.height() > aspect {
                    vec2(avail.height() * aspect, avail.height())
                } else {
                    vec2(avail.width(), avail.width() / aspect)
                };
                let rect = Rect::from_center_size(avail.center(), size.max(vec2(10.0, 10.0)));
                let tex = self.preview_texture(ui.ctx());
                ui.painter().rect_filled(rect.expand(1.0), 3.0, BG0);
                ui.painter().rect_stroke(rect.expand(1.0), 3.0, Stroke::new(1.0, BORDER), StrokeKind::Outside);
                ui.painter().image(tex, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);

                if self.show_grid {
                    let gcol = Color32::from_rgba_unmultiplied(255, 255, 255, 45);
                    for f in [1.0 / 3.0, 2.0 / 3.0] {
                        let gx = rect.left() + rect.width() * f;
                        let gy = rect.top() + rect.height() * f;
                        ui.painter().line_segment([pos2(gx, rect.top()), pos2(gx, rect.bottom())], Stroke::new(1.0, gcol));
                        ui.painter().line_segment([pos2(rect.left(), gy), pos2(rect.right(), gy)], Stroke::new(1.0, gcol));
                    }
                }

                if self.move_on_screen {
                    self.gizmos(ui, rect);
                }
            });
    }

    fn handle_pos(&self, rect: Rect, scene: usize, j: usize) -> egui::Pos2 {
        let v = view(&self.proj, self.t);
        let (w, h) = (self.proj.video.width.max(1) as f32, self.proj.video.height.max(1) as f32);
        let sc = &self.proj.scenes[scene];
        let it = &sc.item[j];
        let (x, y) = item_pos(sc, it, v.st, w, h);
        let pz = (v.z + it.depth * 0.08 * (v.z - 1.0)).max(0.2);
        let (fx, fy) = (((x - v.cx) * pz + w / 2.0) / w, ((y - v.cy) * pz + h / 2.0) / h);
        rect.min + vec2(fx * rect.width(), fy * rect.height())
    }

    pub fn world_to_screen(&self, rect: Rect, nx: f32, ny: f32) -> egui::Pos2 {
        let v = view(&self.proj, self.t);
        let (w, h) = (self.proj.video.width.max(1) as f32, self.proj.video.height.max(1) as f32);
        let (fx, fy) = (((nx * w - v.cx) * v.z + w / 2.0) / w, ((ny * h - v.cy) * v.z + h / 2.0) / h);
        rect.min + vec2(fx * rect.width(), fy * rect.height())
    }

    fn gizmos(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let v = view(&self.proj, self.t);
        if v.idx >= self.proj.scenes.len() {
            return;
        }
        let n = self.proj.scenes[v.idx].item.len();

        // 1. Draggable interactive Light gizmo (when Light tab/target is active)
        let show_light = self.left_view == LeftView::Light || self.prop_target == PropTarget::Light;
        if show_light {
            let lpos = self.proj.scenes[v.idx].light_pos;
            let lp_scr = self.world_to_screen(rect, lpos[0], lpos[1]);
            let lrect = Rect::from_center_size(lp_scr, vec2(28.0, 28.0));
            let lresp = ui.interact(lrect, egui::Id::unique("light_gizmo"), Sense::drag());
            if lresp.dragged() {
                let d = lresp.drag_delta();
                let p = &mut self.proj.scenes[v.idx].light_pos;
                p[0] = (p[0] + d.x / rect.width() / v.z).clamp(0.0, 1.0);
                p[1] = (p[1] + d.y / rect.height() / v.z).clamp(0.0, 1.0);
            }
            let painter = ui.painter_at(rect);
            painter.circle_filled(lp_scr, 12.0, Color32::from_rgba_unmultiplied(251, 191, 36, 45));
            painter.circle_stroke(lp_scr, 12.0, Stroke::new(1.5, ACCENT));
            painter.text(lp_scr, Align2::CENTER_CENTER, "☀", FontId::proportional(14.0), ACCENT);
        }

        // 2. Motion path `to` target handle for selected item
        if let Sel::Item(si, sj) = self.sel {
            if si == v.idx && sj < n {
                if let Some(to) = self.proj.scenes[si].item[sj].to {
                    let p_start = self.world_to_screen(rect, self.proj.scenes[si].item[sj].at[0], self.proj.scenes[si].item[sj].at[1]);
                    let p_end = self.world_to_screen(rect, to[0], to[1]);
                    let painter = ui.painter_at(rect);
                    painter.line_segment([p_start, p_end], Stroke::new(1.5, ORANGE));
                    painter.circle_filled(p_end, 6.0, ORANGE);
                    painter.circle_stroke(p_end, 7.0, Stroke::new(1.0, Color32::WHITE));
                    let tr = Rect::from_center_size(p_end, vec2(20.0, 20.0));
                    let tresp = ui.interact(tr, egui::Id::unique("path_end_gizmo"), Sense::drag());
                    if tresp.dragged() {
                        let d = tresp.drag_delta();
                        if let Some(t_mut) = &mut self.proj.scenes[si].item[sj].to {
                            t_mut[0] = (t_mut[0] + d.x / rect.width() / v.z).clamp(-0.2, 1.2);
                            t_mut[1] = (t_mut[1] + d.y / rect.height() / v.z).clamp(-0.2, 1.2);
                        }
                    }
                }
            }
        }

        // 2b. Interactive Character IK Bone Handles & Pen/Mask Vertex Gizmos
        self.preview_rig_and_pen_gizmos(ui, rect);
        if self.pen_draw_mode || self.mask_edit_mode {
            return;
        }

        // 3. Layer selection & drag on canvas
        let resp = ui.interact(rect, egui::Id::unique("preview_surface"), Sense::click_and_drag());
        let handles: Vec<(usize, egui::Pos2)> = (0..n)
            .filter(|&j| {
                let it = &self.proj.scenes[v.idx].item[j];
                v.st >= it.start && it.end.is_none_or(|e| it.to.is_some() || v.st < e)
            })
            .map(|j| (j, self.handle_pos(rect, v.idx, j)))
            .collect();
        let nearest = |p: egui::Pos2| {
            handles
                .iter()
                .filter(|(_, hp)| hp.distance(p) < 42.0)
                .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)))
                .map(|h| h.0)
        };
        if (resp.clicked() || resp.drag_started()) && !ui.ctx().input(|i| i.modifiers.alt) {
            if let Some(p) = resp.interact_pointer_pos() {
                if let Some(j) = nearest(p) {
                    self.sel = Sel::Item(v.idx, j);
                    self.prop_target = PropTarget::Layer;
                } else {
                    self.sel = Sel::Scene(v.idx);
                }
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
        let show_handles = resp.hovered() || resp.dragged();
        for (j, p) in handles {
            let selected = self.sel == Sel::Item(v.idx, j);
            if selected && show_handles {
                let s = 14.0;
                let b = 5.0;
                let st = Stroke::new(1.8, ACCENT);
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let c = p + vec2(sx * s, sy * s);
                    painter.line_segment([c, c - vec2(sx * b, 0.0)], st);
                    painter.line_segment([c, c - vec2(0.0, sy * b)], st);
                }
                painter.circle_filled(p, 3.5, ACCENT);
            } else if show_handles {
                painter.circle_filled(p, 3.5, Color32::from_white_alpha(130));
            }
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if matches!(self.sel, Sel::Item(_, _)) { egui::CursorIcon::Grab } else { egui::CursorIcon::Default });
        }
    }

    fn transport_row(&mut self, ui: &mut egui::Ui) {
        let step = 1.0 / self.proj.video.fps.max(1) as f32;
        ui.horizontal(|ui| {
            if icon_button(ui, Icon::First, false).on_hover_text("Start (Home)").clicked() {
                self.seek(0.0);
            }
            if icon_button(ui, Icon::PrevShot, false).on_hover_text("Previous shot").clicked() {
                self.jump_prev_shot();
            }
            if icon_button(ui, Icon::StepBack, false).on_hover_text("Step back 1 frame (←)").clicked() {
                self.seek(self.t - step);
            }
            let (icon, tip) = if self.playing { (Icon::Pause, "Pause (Space)") } else { (Icon::Play, "Play (Space)") };
            if icon_button(ui, icon, true).on_hover_text(tip).clicked() {
                self.toggle_play();
            }
            if icon_button(ui, Icon::StepFwd, false).on_hover_text("Step forward 1 frame (→)").clicked() {
                self.seek(self.t + step);
            }
            if icon_button(ui, Icon::NextShot, false).on_hover_text("Next shot").clicked() {
                self.jump_next_shot();
            }
            if icon_button(ui, Icon::Last, false).on_hover_text("End (End)").clicked() {
                self.seek(self.total());
            }

            ui.add_space(8.0);
            if chip(ui, "Loop", self.looping) {
                self.looping = !self.looping;
            }
            if chip(ui, "Guides", self.show_grid) {
                self.show_grid = !self.show_grid;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let reset_btn = egui::Button::new(RichText::new("Start over").size(12.0).color(DANGER_TEXT))
                    .fill(DANGER_FILL)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(100, 38, 42)))
                    .corner_radius(6.0);
                if ui.add(reset_btn).on_hover_text("Reset playhead to start of shot").clicked() {
                    let s = self.scene_start_time(self.cur_scene());
                    self.seek(s);
                }
            });
        });
    }

    fn status_row(&mut self, ui: &mut egui::Ui) {
        let idx = self.cur_scene();
        let dur = self.proj.scenes.get(idx).map_or(0.0, |s| s.duration);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{:.1}s", dur)).monospace().size(12.0).color(MUTED));
            let (mr, mresp) = ui.allocate_exact_size(vec2(26.0, 22.0), Sense::click());
            ui.painter().rect_filled(mr, 5.0, if mresp.hovered() { BG3 } else { BG2 });
            if self.muted {
                ui.painter().rect_stroke(mr, 5.0, Stroke::new(1.0, ORANGE), StrokeKind::Inside);
            }
            icons::paint(
                ui.painter(),
                mr.center(),
                13.0,
                if self.muted { VecIcon::SoundOff } else { VecIcon::SoundOn },
                if self.muted { ORANGE } else { TEXT },
            );
            if mresp.on_hover_text("Mute / unmute audio preview").clicked() {
                self.muted = !self.muted;
                if self.muted {
                    self.player.stop();
                } else if self.playing {
                    self.player.play(&self.proj, self.t);
                }
            }
            ui.label(RichText::new(format!("Scene 1, shot {}", idx + 1)).size(12.0).color(TEXT));
            pro_checkbox(ui, &mut self.move_on_screen, "Move on screen");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("quality_combo")
                    .selected_text(if self.quality_full { "Full" } else { "Draft" })
                    .width(68.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.quality_full, true, "Full");
                        ui.selectable_value(&mut self.quality_full, false, "Draft");
                    });
                ui.label(RichText::new("Quality").size(12.0).color(MUTED));
            });
        });
    }
}
