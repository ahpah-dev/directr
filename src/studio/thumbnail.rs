//! Dedicated interactive Thumbnail Studio: 16:9 canvas, live drag/light gizmos, presets, YouTube feed previews & layer inspector.
use crate::theme::*;
use crate::app::Studio;
use directr::canvas::hex;
use directr::scene::{render, Item, Project, Video};
use directr::styles::{build_thumbnail_preset, LIGHT_PRESETS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextureOptions};

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title).small().strong().color(MUTED));
}

fn color_row(ui: &mut egui::Ui, label: &str, h: &mut String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut c = hex(h);
            if egui::color_picker::color_edit_button_srgb(ui, &mut c).changed() {
                *h = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            }
            ui.label(RichText::new(h.as_str()).monospace().size(11.0).color(MUTED));
        });
    });
}

impl Studio {
    fn ensure_thumbnail(&mut self) {
        if self.proj.thumbnail.is_none() {
            self.proj.thumbnail = Some(build_thumbnail_preset("mystery"));
        }
    }

    fn thumbnail_project(&self, width: usize) -> Project {
        let mut sc = self.proj.thumbnail.clone().unwrap_or_else(|| build_thumbnail_preset("mystery"));
        sc.duration = 10.0;
        sc.transition = "cut".into();
        for it in &mut sc.item {
            it.start = 0.0;
            it.end = None;
            it.anim = "none".into();
            it.action = "none".into();
        }
        Project {
            video: Video {
                width,
                height: (width * 9 / 16).max(1),
                fps: 30,
                style: self.proj.video.style.clone(),
                ..Video::default()
            },
            scenes: vec![sc],
            audio: vec![],
            thumbnail: None,
        }
    }

    fn thumbnail_texture(&mut self, ctx: &egui::Context) -> egui::TextureId {
        let interactive = ctx.input(|i| i.pointer.any_down());
        let w = if interactive { 560 } else { 960 };
        let key = (self.version, w);
        if self.thumb_tex.is_none() || self.thumb_tex_key != key {
            let tp = self.thumbnail_project(w);
            let cv = render(&tp, 0.5);
            let img = egui::ColorImage::from_rgb([cv.w, cv.h], &cv.rgb());
            match &mut self.thumb_tex {
                Some(t) => t.set(img, TextureOptions::LINEAR),
                None => self.thumb_tex = Some(ctx.load_texture("thumb_studio", img, TextureOptions::LINEAR)),
            }
            self.thumb_tex_key = key;
        }
        self.thumb_tex.as_ref().unwrap().id()
    }

    pub fn mode_thumbnail(&mut self, ui: &mut egui::Ui) {
        self.ensure_thumbnail();
        let tex_id = self.thumbnail_texture(ui.ctx());

        // Left Panel: Presets, Add Elements, Guides & YouTube Feed Preview
        egui::Panel::left("thumb_left")
            .resizable(true)
            .default_size(306.0)
            .size_range(270.0..=380.0)
            .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::same(12)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new("Thumbnail Studio").heading().color(ACCENT));
                    ui.label(RichText::new("Dedicated 16:9 canvas with drag-and-drop layers & feed check.").small().color(MUTED));

                    section(ui, "LAYOUT PRESETS");
                    ui.horizontal_wrapped(|ui| {
                        for (id, name) in [("mystery", "Mystery"), ("shock", "Big Shock"), ("data", "Data Chart"), ("split", "Before/After")] {
                            if soft_button(ui, name).clicked() {
                                self.proj.thumbnail = Some(build_thumbnail_preset(id));
                                self.thumb_sel = 0;
                                self.say(format!("Loaded {name} thumbnail"));
                            }
                        }
                    });
                    if soft_button(ui, "Clone from Current Video Shot").clicked() {
                        let i = self.cur_scene();
                        if let Some(sc) = self.proj.scenes.get(i).cloned() {
                            self.proj.thumbnail = Some(sc);
                            self.thumb_sel = 0;
                            self.say("Copied current shot into Thumbnail Studio");
                        }
                    }

                    section(ui, "ADD THUMBNAIL ELEMENTS");
                    ui.horizontal_wrapped(|ui| {
                        let mut add_it: Option<Item> = None;
                        if soft_button(ui, "+ Headline").clicked() {
                            add_it = Some(Item {
                                kind: "text".into(),
                                text: "THE [TRUTH]".into(),
                                at: [0.34, 0.36],
                                size: 11.5,
                                font: "bold".into(),
                                color: "#f7f6f1".into(),
                                highlight_color: "#dc2626".into(),
                                highlight_text: "#ffffff".into(),
                                shadow: true,
                                ..Item::default()
                            });
                        }
                        if soft_button(ui, "+ Character").clicked() {
                            add_it = Some(Item {
                                kind: "character".into(),
                                sprite: "executive".into(),
                                at: [0.55, 0.88],
                                size: 1.45,
                                color: "#1e293b".into(),
                                shadow: true,
                                catch_light: true,
                                ..Item::default()
                            });
                        }
                        if soft_button(ui, "+ Polaroid").clicked() {
                            add_it = Some(Item {
                                kind: "rect".into(),
                                at: [0.72, 0.48],
                                w: 0.24,
                                h: 0.38,
                                rotation: 10.0,
                                color: "#1e293b".into(),
                                frame_style: "polaroid".into(),
                                text: "Proof".into(),
                                shadow: true,
                                ..Item::default()
                            });
                        }
                        if soft_button(ui, "+ Red Arrow").clicked() {
                            add_it = Some(Item {
                                kind: "arrow".into(),
                                at: [0.32, 0.60],
                                to: Some([0.60, 0.44]),
                                thickness: 6.5,
                                wobble: 3.0,
                                color: "#ef4444".into(),
                                ..Item::default()
                            });
                        }
                        if soft_button(ui, "+ Zoom Lens").clicked() {
                            add_it = Some(Item {
                                kind: "magnifying_glass".into(),
                                at: [0.60, 0.48],
                                r: 0.11,
                                color: "#f7f6f1".into(),
                                ..Item::default()
                            });
                        }
                        if soft_button(ui, "+ Pie Chart").clicked() {
                            add_it = Some(Item {
                                kind: "pie_chart".into(),
                                at: [0.68, 0.52],
                                r: 0.20,
                                color: "#dc2626".into(),
                                highlight_color: "#2563eb".into(),
                                dur: 0.05,
                                ..Item::default()
                            });
                        }
                        if soft_button(ui, "+ Image…").clicked() {
                            if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                                add_it = Some(Item {
                                    kind: "image".into(),
                                    file: f.to_string_lossy().into(),
                                    at: [0.5, 0.5],
                                    w: 0.45,
                                    shadow: true,
                                    catch_light: true,
                                    ..Item::default()
                                });
                            }
                        }
                        if let Some(it) = add_it {
                            if let Some(sc) = &mut self.proj.thumbnail {
                                sc.item.push(it);
                                self.thumb_sel = sc.item.len() - 1;
                            }
                        }
                    });

                    section(ui, "CANVAS GUIDES");
                    pro_checkbox(ui, &mut self.show_grid, "Rule of Thirds grid");
                    pro_checkbox(ui, &mut self.thumb_safe_zone, "YouTube 12:34 badge safe zone");

                    section(ui, "YOUTUBE FEED TEST");
                    ui.add(egui::TextEdit::singleline(&mut self.thumb_title).desired_width(f32::INFINITY).hint_text("Video title…"));
                    ui.add_space(6.0);
                    Frame::new().fill(BG2).corner_radius(8.0).inner_margin(8.0).show(ui, |ui| {
                        let (tr, _) = ui.allocate_exact_size(vec2(262.0, 147.0), Sense::hover());
                        ui.painter().image(tex_id, tr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                        let badge = Rect::from_min_size(tr.right_bottom() - vec2(44.0, 20.0), vec2(38.0, 15.0));
                        ui.painter().rect_filled(badge, 3.0, Color32::from_black_alpha(220));
                        ui.painter().text(badge.center(), Align2::CENTER_CENTER, "12:34", FontId::monospace(10.0), Color32::WHITE);
                        ui.add_space(5.0);
                        ui.label(RichText::new(&self.thumb_title).strong().size(13.0).color(TEXT));
                        ui.label(RichText::new("Directr Studio · 420K views · 2 hours ago").small().color(MUTED));
                    });
                });
            });

        // Right Panel: Thumbnail Layer & Lighting Inspector
        egui::Panel::right("thumb_right")
            .resizable(true)
            .default_size(320.0)
            .size_range(280.0..=400.0)
            .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::same(12)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new("Thumbnail Layers").strong().size(15.0).color(TEXT));
                    ui.add_space(4.0);
                    let mut del_idx = None;
                    let mut dup_idx = None;
                    let mut swap_pair = None;
                    if let Some(sc) = &mut self.proj.thumbnail {
                        let n = sc.item.len();
                        ui.horizontal_wrapped(|ui| {
                            for j in 0..n {
                                let name = sc.item[j].display_name(j);
                                if chip(ui, &name, self.thumb_sel == j) {
                                    self.thumb_sel = j;
                                }
                            }
                        });
                        ui.add_space(6.0);

                        if self.thumb_sel < n {
                            let j = self.thumb_sel;
                            let it = &mut sc.item[j];
                            Frame::new().fill(BG2).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(it.display_name(j)).strong().color(TEXT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(RichText::new(&it.kind).small().color(ACCENT));
                                    });
                                });
                                ui.add_space(4.0);
                                if it.kind == "text" {
                                    ui.add(egui::TextEdit::multiline(&mut it.text).desired_rows(2).desired_width(f32::INFINITY));
                                    ui.horizontal_wrapped(|ui| {
                                        for (id, n) in [("bold", "Bold"), ("sans", "Sans"), ("serif", "Serif"), ("mono", "Mono")] {
                                            if chip(ui, n, it.font == id) {
                                                it.font = id.into();
                                            }
                                        }
                                    });
                                    slider_reset(ui, "Text size", &mut it.size, 3.0..=24.0, 11.5, "", 1);
                                } else if it.kind == "character" {
                                    slider_reset(ui, "Scale", &mut it.size, 0.4..=2.8, 1.45, "×", 2);
                                } else if matches!(it.kind.as_str(), "rect" | "image") {
                                    slider_reset(ui, "Width", &mut it.w, 0.05..=1.2, 0.25, "", 2);
                                } else if matches!(it.kind.as_str(), "pie_chart" | "magnifying_glass" | "circle") {
                                    slider_reset(ui, "Radius", &mut it.r, 0.04..=0.5, 0.16, "", 2);
                                }

                                slider_reset(ui, "Rotation", &mut it.rotation, -180.0..=180.0, 0.0, "°", 0);
                                let mut op = it.opacity * 100.0;
                                if slider_reset(ui, "Opacity", &mut op, 0.0..=100.0, 100.0, "%", 0) {
                                    it.opacity = op / 100.0;
                                }
                                color_row(ui, "Color", &mut it.color);
                                if it.kind == "text" || it.kind == "pie_chart" {
                                    color_row(ui, "Highlight", &mut it.highlight_color);
                                }
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    pro_checkbox(ui, &mut it.mirror, "Mirror");
                                    pro_checkbox(ui, &mut it.shadow, "Shadow");
                                    pro_checkbox(ui, &mut it.catch_light, "Catch light");
                                });
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    if j + 1 < n && soft_button(ui, "Forward").clicked() {
                                        swap_pair = Some((j, j + 1));
                                    }
                                    if j > 0 && soft_button(ui, "Back").clicked() {
                                        swap_pair = Some((j, j - 1));
                                    }
                                    if soft_button(ui, "Duplicate").clicked() {
                                        dup_idx = Some(j);
                                    }
                                    if ui.button(RichText::new("Delete").color(DANGER_TEXT)).clicked() {
                                        del_idx = Some(j);
                                    }
                                });
                            });
                        }

                        if let Some((a, b)) = swap_pair {
                            sc.item.swap(a, b);
                            self.thumb_sel = b;
                        }
                        if let Some(j) = dup_idx {
                            let mut c = sc.item[j].clone();
                            c.at[0] = (c.at[0] + 0.04).min(0.95);
                            c.at[1] = (c.at[1] + 0.04).min(0.95);
                            sc.item.push(c);
                            self.thumb_sel = sc.item.len() - 1;
                        }
                        if let Some(j) = del_idx {
                            sc.item.remove(j);
                            self.thumb_sel = self.thumb_sel.min(sc.item.len().saturating_sub(1));
                        }

                        section(ui, "THUMBNAIL LIGHTING");
                        Frame::new().fill(BG2).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::ComboBox::from_id_salt("thumb_light_cb")
                                .selected_text(LIGHT_PRESETS.iter().find(|l| l.id == sc.light).map_or(sc.light.as_str(), |l| l.name))
                                .width(ui.available_width() - 8.0)
                                .show_ui(ui, |ui| {
                                    for lp in LIGHT_PRESETS {
                                        if ui.selectable_label(sc.light == lp.id, lp.name).clicked() {
                                            sc.light = lp.id.into();
                                            sc.light_pos = lp.pos;
                                            sc.light_color = lp.color.into();
                                            sc.light_intensity = lp.intensity;
                                            sc.light_ambient = lp.ambient;
                                            sc.light_radius = lp.radius;
                                            sc.light_pattern = lp.pattern.into();
                                        }
                                    }
                                });
                            slider_reset(ui, "Light intensity", &mut sc.light_intensity, 0.0..=1.8, 1.0, "", 2);
                            slider_reset(ui, "Ambient", &mut sc.light_ambient, 0.05..=1.0, 0.44, "", 2);
                        });
                    }
                });
            });

        // Center Interactive 16:9 Stage
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_STAGE))
            .show(ui, |ui| {
                egui::Panel::bottom("thumb_bottom")
                    .exact_size(48.0)
                    .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::symmetric(14, 8)))
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.label(RichText::new("1280 × 720 (16:9) · Drag layers or ☀ light directly on canvas").small().color(MUTED));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if gold_button(ui, "Export 1280×720 PNG…", vec2(158.0, 28.0)).clicked() {
                                    self.export_thumbnail_png(1280);
                                }
                                if soft_button(ui, "Export 4K PNG…").clicked() {
                                    self.export_thumbnail_png(3840);
                                }
                            });
                        });
                    });

                let stage = ui.available_rect_before_wrap();
                paint_stage_grid(ui.painter(), stage);
                let avail = stage.shrink(20.0);
                let aspect = 16.0 / 9.0;
                let size = if avail.width() / avail.height() > aspect {
                    vec2(avail.height() * aspect, avail.height())
                } else {
                    vec2(avail.width(), avail.width() / aspect)
                };
                let rect = Rect::from_center_size(avail.center(), size.max(vec2(20.0, 20.0)));
                ui.painter().rect_filled(rect.expand(1.0), 3.0, BG0);
                ui.painter().rect_stroke(rect.expand(1.0), 3.0, Stroke::new(1.0, BORDER), StrokeKind::Outside);
                ui.painter().image(tex_id, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);

                if self.show_grid {
                    let gcol = Color32::from_rgba_unmultiplied(255, 255, 255, 42);
                    for f in [1.0 / 3.0, 2.0 / 3.0] {
                        ui.painter().line_segment([pos2(rect.left() + rect.width() * f, rect.top()), pos2(rect.left() + rect.width() * f, rect.bottom())], Stroke::new(1.0, gcol));
                        ui.painter().line_segment([pos2(rect.left(), rect.top() + rect.height() * f), pos2(rect.right(), rect.top() + rect.height() * f)], Stroke::new(1.0, gcol));
                    }
                }
                if self.thumb_safe_zone {
                    let safe = Rect::from_min_size(
                        rect.right_bottom() - vec2(rect.width() * 0.14, rect.height() * 0.11),
                        vec2(rect.width() * 0.115, rect.height() * 0.075),
                    );
                    ui.painter().rect_filled(safe, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 185));
                    ui.painter().rect_stroke(safe, 4.0, Stroke::new(1.0, ORANGE), StrokeKind::Inside);
                    ui.painter().text(safe.center(), Align2::CENTER_CENTER, "12:34", FontId::monospace(12.0), Color32::WHITE);
                }

                // Interactive layer & light gizmos on thumbnail canvas
                self.thumbnail_gizmos(ui, rect);
            });
    }

    fn thumbnail_gizmos(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let Some(sc) = &mut self.proj.thumbnail else { return };
        // Light handle
        let lp_scr = rect.min + vec2(sc.light_pos[0] * rect.width(), sc.light_pos[1] * rect.height());
        let lresp = ui.interact(Rect::from_center_size(lp_scr, vec2(26.0, 26.0)), egui::Id::unique("thumb_light_gizmo"), Sense::drag());
        if lresp.dragged() {
            let d = lresp.drag_delta();
            sc.light_pos[0] = (sc.light_pos[0] + d.x / rect.width()).clamp(0.0, 1.0);
            sc.light_pos[1] = (sc.light_pos[1] + d.y / rect.height()).clamp(0.0, 1.0);
        }

        let resp = ui.interact(rect, egui::Id::unique("thumb_surface"), Sense::click_and_drag());
        let handles: Vec<(usize, egui::Pos2)> = sc
            .item
            .iter()
            .enumerate()
            .map(|(j, it)| (j, rect.min + vec2(it.at[0] * rect.width(), it.at[1] * rect.height())))
            .collect();

        if (resp.clicked() || resp.drag_started()) && !ui.ctx().input(|i| i.modifiers.alt) {
            if let Some(p) = resp.interact_pointer_pos() {
                if let Some((j, _)) = handles.iter().filter(|(_, hp)| hp.distance(p) < 52.0).min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))) {
                    self.thumb_sel = *j;
                }
            }
        }
        if resp.dragged() {
            if let Some(it) = sc.item.get_mut(self.thumb_sel) {
                let d = resp.drag_delta();
                it.at[0] = (it.at[0] + d.x / rect.width()).clamp(-0.1, 1.1);
                it.at[1] = (it.at[1] + d.y / rect.height()).clamp(-0.1, 1.1);
            }
        }

        let painter = ui.painter_at(rect);
        if resp.hovered() || resp.dragged() || lresp.hovered() || lresp.dragged() {
            painter.circle_filled(lp_scr, 10.0, Color32::from_rgba_unmultiplied(251, 191, 36, 40));
            painter.circle_stroke(lp_scr, 10.0, Stroke::new(1.3, ACCENT));
            painter.text(lp_scr, Align2::CENTER_CENTER, "☀", FontId::proportional(12.0), ACCENT);
            for (j, p) in handles {
                if j == self.thumb_sel {
                    let s = 14.0;
                    let b = 5.0;
                    let st = Stroke::new(1.8, ACCENT);
                    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        let c = p + vec2(sx * s, sy * s);
                        painter.line_segment([c, c - vec2(sx * b, 0.0)], st);
                        painter.line_segment([c, c - vec2(0.0, sy * b)], st);
                    }
                    painter.circle_filled(p, 3.5, ACCENT);
                } else {
                    painter.circle_filled(p, 3.5, Color32::from_white_alpha(120));
                }
            }
        }
    }

    fn export_thumbnail_png(&mut self, width: usize) {
        if let Some(p) = rfd::FileDialog::new().set_file_name(format!("thumbnail_{width}w.png")).add_filter("PNG", &["png"]).save_file() {
            let tp = self.thumbnail_project(width);
            let cv = render(&tp, 0.5);
            if let Err(e) = directr::export::write_png(&p.to_string_lossy(), cv.w, cv.h, &cv.rgb()) {
                self.say(format!("Export error: {e}"));
            } else {
                self.say(format!("Saved {}×{} thumbnail PNG", cv.w, cv.h));
            }
        }
    }
}
