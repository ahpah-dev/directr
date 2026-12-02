//! Right Properties panel matching Dinoctor: Target selector + Place / Color / Moves / Blend tabs.
use crate::app::{LayerTab, Mode, PropTarget, Sel, Studio};
use crate::library::directr_color;
use crate::theme::*;
use directr::canvas::hex;
use directr::scene::{Bg, Item};
use directr::styles::{CAMERA_PRESETS, LIGHT_PRESETS};
use eframe::egui::{self, vec2, Frame, Margin, RichText, Stroke};

fn section(ui: &mut egui::Ui, s: &str) {
    ui.add_space(5.0);
    ui.label(RichText::new(s).small().strong().color(MUTED));
}

fn color_hex(ui: &mut egui::Ui, label: &str, h: &mut String) {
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
    pub fn inspector_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("inspector")
            .resizable(true)
            .default_size(340.0)
            .size_range(290.0..=440.0)
            .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::same(12)))
            .show(ui, |ui| {
                // Header: Properties + Learn to direct
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Properties").strong().size(15.5).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if soft_button(ui, "Learn to direct").clicked() {
                            self.mode = Mode::Learn;
                        }
                    });
                });
                ui.add_space(6.0);

                // Target selector row: Layer dropdown + Camera | Background | World | Light | Shot
                let si = self.target_scene();
                let item_count = self.proj.scenes.get(si).map_or(0, |s| s.item.len());
                let cur_item_idx = match self.sel {
                    Sel::Item(i, j) if i == si && j < item_count => Some(j),
                    _ if item_count > 0 => Some(0),
                    _ => None,
                };

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    let layer_lbl = cur_item_idx
                        .map(|j| self.proj.scenes[si].item[j].display_name(j))
                        .unwrap_or_else(|| "No layers".into());
                    egui::ComboBox::from_id_salt("prop_layer_pick")
                        .selected_text(RichText::new(layer_lbl).size(12.0).color(if self.prop_target == PropTarget::Layer { GOLD_TEXT } else { TEXT }))
                        .width(104.0)
                        .show_ui(ui, |ui| {
                            for j in 0..item_count {
                                let name = self.proj.scenes[si].item[j].display_name(j);
                                if ui.selectable_label(self.sel == Sel::Item(si, j), name).clicked() {
                                    self.sel = Sel::Item(si, j);
                                    self.prop_target = PropTarget::Layer;
                                }
                            }
                        });

                    for (tgt, name) in [
                        (PropTarget::Camera, "Camera"),
                        (PropTarget::Background, "Background"),
                        (PropTarget::World, "World"),
                        (PropTarget::Light, "Light"),
                        (PropTarget::Shot, "Shot"),
                    ] {
                        if chip(ui, name, self.prop_target == tgt) {
                            self.prop_target = tgt;
                        }
                    }
                });
                ui.add_space(6.0);

                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if let Sel::Audio(k) = self.sel {
                        if k < self.proj.audio.len() && self.prop_target == PropTarget::Layer {
                            self.audio_props(ui, k);
                            return;
                        }
                    }
                    match self.prop_target {
                        PropTarget::Layer => {
                            if let Sel::Item(i, j) = self.sel {
                                if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                                    self.layer_card(ui, i, j);
                                    return;
                                }
                            }
                            if item_count > 0 {
                                self.sel = Sel::Item(si, 0);
                                self.layer_card(ui, si, 0);
                            } else {
                                ui.label(RichText::new("No layers in this shot yet. Add text, characters, images, or charts from the left panel.").color(MUTED));
                            }
                        }
                        PropTarget::Camera => self.camera_props(ui, si),
                        PropTarget::Background => self.bg_props(ui, si),
                        PropTarget::World => self.world_props(ui),
                        PropTarget::Light => self.light_props(ui, si),
                        PropTarget::Shot => self.shot_props(ui, si),
                    }
                });
            });
    }

    fn layer_card(&mut self, ui: &mut egui::Ui, i: usize, j: usize) {
        let name = self.proj.scenes[i].item[j].display_name(j);
        let dur = self.proj.scenes[i].duration;
        let n = self.proj.scenes[i].item.len();

        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&name).strong().size(13.5).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(&self.proj.scenes[i].item[j].kind).small().color(ACCENT));
                });
            });
            ui.add_space(4.0);
            seg_group(ui, |ui| {
                for (tab, label) in [
                    (LayerTab::Place, "Place"),
                    (LayerTab::Color, "Color"),
                    (LayerTab::Moves, "Moves"),
                    (LayerTab::Rig, "Rig"),
                    (LayerTab::Blend, "Blend"),
                ] {
                    if seg_tab(ui, label, self.layer_tab == tab) {
                        self.layer_tab = tab;
                    }
                }
            });
            ui.add_space(4.0);

            let mut act = 0; // 1 fwd, 2 back, 3 dup, 4 del
            if self.layer_tab == LayerTab::Rig {
                self.rig_tab_ui(ui, i, j);
            } else {
                let mut open_cust = false;
                let it = &mut self.proj.scenes[i].item[j];
                if matches!(it.kind.as_str(), "character" | "sprite") {
                    if gold_button(ui, "Customize Graphics / Pixels…", vec2(ui.available_width(), 28.0)).clicked() {
                        open_cust = true;
                    }
                    ui.add_space(4.0);
                }
                match self.layer_tab {
                    LayerTab::Place => place_tab(ui, it),
                    LayerTab::Color => color_tab(ui, it),
                    LayerTab::Moves => moves_tab(ui, it, dur),
                    LayerTab::Blend => blend_tab(ui, it, j, n, &mut act),
                    LayerTab::Rig => {}
                }
                if self.layer_tab == LayerTab::Blend {
                    self.pen_mask_section(ui, i, j);
                }
                if open_cust {
                    self.customizer.open = true;
                }
            }

            match act {
                1 => {
                    self.proj.scenes[i].item.swap(j, j + 1);
                    self.sel = Sel::Item(i, j + 1);
                }
                2 => {
                    self.proj.scenes[i].item.swap(j, j - 1);
                    self.sel = Sel::Item(i, j - 1);
                }
                3 => self.duplicate_selected(),
                4 => self.delete_selected(),
                _ => {}
            }
        });
    }

    fn audio_props(&mut self, ui: &mut egui::Ui, k: usize) {
        let mut del = false;
        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            let a = &mut self.proj.audio[k];
            ui.set_width(ui.available_width());
            let title = if !a.label.is_empty() { a.label.clone() } else { a.sfx.clone() };
            ui.label(RichText::new(format!("Audio · {title}")).strong().color(AUDIO_WAVE));
            ui.add_space(6.0);
            slider_reset(ui, "Start time", &mut a.start, 0.0..=600.0, 0.0, "s", 2);
            slider_reset(ui, "Volume", &mut a.volume, 0.0..=1.5, 1.0, "", 2);
            ui.horizontal(|ui| {
                ui.checkbox(&mut a.muted, "Mute");
                ui.checkbox(&mut a.solo, "Solo");
            });
            ui.add_space(6.0);
            if ui.button("Delete audio clip").clicked() {
                del = true;
            }
        });
        if del {
            self.delete_selected();
        }
    }

    fn camera_props(&mut self, ui: &mut egui::Ui, i: usize) {
        let sc = &mut self.proj.scenes[i];
        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("Camera · Shot {}", i + 1)).strong().color(TEXT));
            ui.add_space(4.0);
            egui::ComboBox::from_id_salt("cam_preset")
                .selected_text(CAMERA_PRESETS.iter().find(|c| c.id == sc.camera).map_or(sc.camera.as_str(), |c| c.name))
                .width(ui.available_width() - 8.0)
                .show_ui(ui, |ui| {
                    for c in CAMERA_PRESETS {
                        if ui.selectable_label(sc.camera == c.id, format!("{} ({})", c.name, c.feeling)).clicked() {
                            sc.camera = c.id.into();
                        }
                    }
                });
            ui.add_space(6.0);
            slider_reset(ui, "Move strength", &mut sc.camera_amount, 0.0..=1.0, 0.25, "", 2);
            slider_reset(ui, "Dutch roll", &mut sc.camera_rotation, -35.0..=35.0, 0.0, "°", 1);
            if !sc.keyframes.is_empty() {
                section(ui, &format!("KEYFRAMES ({})", sc.keyframes.len()));
                if ui.button("Clear keyframes (use preset)").clicked() {
                    sc.keyframes.clear();
                }
            }
        });
    }

    fn bg_props(&mut self, ui: &mut egui::Ui, i: usize) {
        let sc = &mut self.proj.scenes[i];
        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Background & Floor").strong().color(TEXT));
            ui.add_space(6.0);
            let (mut top, mut bot) = match &sc.bg {
                Some(Bg::Two([a, b])) => (a.clone(), b.clone()),
                Some(Bg::One(s)) if s.starts_with('#') => (s.clone(), s.clone()),
                _ => ("#0e0f14".into(), "#1d1f28".into()),
            };
            let (ta, tb) = (top.clone(), bot.clone());
            color_hex(ui, "Top color", &mut top);
            color_hex(ui, "Bottom color", &mut bot);
            if top != ta || bot != tb {
                sc.bg = Some(Bg::Two([top, bot]));
            }
            let mut has_ground = sc.ground.is_some();
            if ui.checkbox(&mut has_ground, "Floor plane").changed() {
                sc.ground = has_ground.then_some(0.84);
            }
            if let Some(g) = &mut sc.ground {
                slider_reset(ui, "Floor Y", g, 0.35..=0.96, 0.84, "", 2);
                color_hex(ui, "Floor color", &mut sc.ground_color);
            }
        });
    }

    fn world_props(&mut self, ui: &mut egui::Ui) {
        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("World & Export Specs").strong().color(TEXT));
            section(ui, "RESOLUTION");
            ui.horizontal_wrapped(|ui| {
                for (w, h, n) in [(1280, 720, "720p"), (1920, 1080, "1080p"), (2560, 1440, "2K"), (3840, 2160, "4K"), (1080, 1920, "9:16"), (1080, 1080, "1:1")] {
                    if chip(ui, n, self.proj.video.width == w && self.proj.video.height == h) {
                        self.proj.video.width = w;
                        self.proj.video.height = h;
                    }
                }
            });
            section(ui, "FRAME RATE");
            ui.horizontal(|ui| {
                for f in [24, 30, 60] {
                    if chip(ui, &format!("{f} fps"), self.proj.video.fps == f) {
                        self.proj.video.fps = f;
                    }
                }
            });
            section(ui, "EXPORT MOTION BLUR");
            let mut mb = self.proj.video.motion_blur * 100.0;
            if slider_reset(ui, "Shutter blur", &mut mb, 0.0..=100.0, 0.0, "%", 0) {
                self.proj.video.motion_blur = mb / 100.0;
            }
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{} shots · {:.1}s total · {} audio clips", self.proj.scenes.len(), self.total(), self.proj.audio.len())).small().color(MUTED));
        });
    }

    fn light_props(&mut self, ui: &mut egui::Ui, i: usize) {
        let sc = &mut self.proj.scenes[i];
        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Interactive Light Source").strong().color(ACCENT));
            ui.label(RichText::new("Drag the ☀ handle directly on the preview canvas.").small().color(MUTED));
            ui.add_space(4.0);
            egui::ComboBox::from_id_salt("light_preset_cb")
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
            ui.add_space(4.0);
            color_hex(ui, "Light color", &mut sc.light_color);
            slider_reset(ui, "Intensity", &mut sc.light_intensity, 0.0..=1.8, 0.95, "", 2);
            slider_reset(ui, "Ambient", &mut sc.light_ambient, 0.05..=1.0, 0.42, "", 2);
            slider_reset(ui, "Radius", &mut sc.light_radius, 0.2..=1.5, 0.78, "", 2);
            slider_reset(ui, "Light X", &mut sc.light_pos[0], 0.0..=1.0, 0.34, "", 2);
            slider_reset(ui, "Light Y", &mut sc.light_pos[1], 0.0..=1.0, 0.25, "", 2);
        });
    }

    fn shot_props(&mut self, ui: &mut egui::Ui, i: usize) {
        let sc = &mut self.proj.scenes[i];
        Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("Shot {} Settings", i + 1)).strong().color(TEXT));
            slider_reset(ui, "Duration", &mut sc.duration, 0.3..=60.0, 3.5, "s", 1);
            section(ui, "SCRIPT / CAPTION NOTE");
            ui.add(egui::TextEdit::multiline(&mut sc.script_line).desired_rows(2).desired_width(f32::INFINITY).hint_text("Spoken narration line for this shot…"));
            section(ui, "TRANSITION IN");
            ui.horizontal_wrapped(|ui| {
                for (m, n) in [("cut", "Cut"), ("fade", "Fade"), ("crossfade", "Crossfade"), ("wipe_left", "Wipe"), ("zoom_in", "Zoom")] {
                    if chip(ui, n, sc.transition == m) {
                        sc.transition = m.into();
                    }
                }
            });
        });
    }
}

fn place_tab(ui: &mut egui::Ui, it: &mut Item) {
    // Size slider mapped cleanly depending on kind
    match it.kind.as_str() {
        "text" | "sprite" => {
            let mut pct = it.size * 10.0;
            if slider_reset(ui, "Size", &mut pct, 15.0..=300.0, 80.0, "%", 0) {
                it.size = pct / 10.0;
            }
        }
        "character" => {
            let mut pct = it.size * 100.0;
            if slider_reset(ui, "Size", &mut pct, 25.0..=300.0, 115.0, "%", 0) {
                it.size = pct / 100.0;
            }
        }
        "image" | "rect" | "bar_chart" => {
            let mut pct = it.w * 250.0;
            let aspect = if it.w > 0.01 { it.h / it.w } else { 1.0 };
            if slider_reset(ui, "Size", &mut pct, 15.0..=350.0, 100.0, "%", 0) {
                it.w = pct / 250.0;
                if it.kind == "rect" || it.kind == "bar_chart" {
                    it.h = it.w * aspect;
                }
            }
        }
        "circle" | "pie_chart" | "magnifying_glass" => {
            let mut pct = it.r * 1000.0;
            if slider_reset(ui, "Size", &mut pct, 15.0..=350.0, 100.0, "%", 0) {
                it.r = pct / 1000.0;
            }
        }
        _ => {}
    }

    // Dinoctor-style Up/down, Left/right, Near/far, Rotation
    let mut ud = (0.5 - it.at[1]) * 10.0;
    if slider_reset(ui, "Up / down", &mut ud, -7.0..=7.0, 0.0, "", 1) {
        it.at[1] = 0.5 - ud / 10.0;
    }
    let mut lr = (it.at[0] - 0.5) * 10.0;
    if slider_reset(ui, "Left / right", &mut lr, -7.0..=7.0, 0.0, "", 1) {
        it.at[0] = 0.5 + lr / 10.0;
    }
    slider_reset(ui, "Near / far", &mut it.depth, -5.0..=5.0, 0.0, "", 1);
    slider_reset(ui, "Rotation", &mut it.rotation, -180.0..=180.0, 0.0, "°", 0);

    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        pro_checkbox(ui, &mut it.mirror, "Mirror");
        pro_checkbox(ui, &mut it.shadow, "Shadow");
        pro_checkbox(ui, &mut it.catch_light, "Catch the light");
    });

    // Kind-specific quick editors
    match it.kind.as_str() {
        "text" => {
            section(ui, "TEXT CONTENT  ([word] = pill)");
            ui.add(egui::TextEdit::multiline(&mut it.text).desired_rows(2).desired_width(f32::INFINITY));
            pro_checkbox(ui, &mut it.word_lock, "Word-locked spoken highlight (sync to Voice)");
            ui.horizontal_wrapped(|ui| {
                for (id, n) in [("bold", "Bold"), ("sans", "Sans"), ("serif", "Serif"), ("mono", "Mono"), ("pixel", "Pixel")] {
                    if chip(ui, n, it.font == id) {
                        it.font = id.into();
                    }
                }
            });
        }
        "pen" => {
            section(ui, "PEN VECTOR SHAPE");
            pro_checkbox(ui, &mut it.closed, "Closed filled polygon");
            slider_reset(ui, "Stroke width", &mut it.thickness, 1.0..=24.0, 3.0, "px", 1);
            ui.label(RichText::new(format!("{} anchor points — drag yellow dots on canvas.", it.points.len())).small().color(MUTED));
            if ui.button("Clear vertices").clicked() {
                it.points.clear();
            }
        }
        "image" | "rect" => {
            section(ui, "FRAME STYLE");
            ui.horizontal_wrapped(|ui| {
                for (id, n) in [("none", "None"), ("polaroid", "Polaroid"), ("taped", "Taped"), ("rounded", "Rounded")] {
                    if chip(ui, n, it.frame_style == id) {
                        it.frame_style = id.into();
                    }
                }
            });
            if it.frame_style == "polaroid" {
                ui.add(egui::TextEdit::singleline(&mut it.text).desired_width(f32::INFINITY).hint_text("Polaroid bottom caption…"));
            }
            if it.kind == "image" && ui.button("Replace image…").clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                    it.file = f.to_string_lossy().into();
                }
            }
        }
        "sprite" => {
            let mut custom = !it.art.is_empty();
            if ui.checkbox(&mut custom, "Custom pixel art").changed() {
                it.art = if custom {
                    directr::data::sprite(&it.sprite).map_or(vec!["cc".into(), "cc".into()], |a| a.iter().map(|s| s.to_string()).collect())
                } else {
                    vec![]
                };
            }
            if custom {
                let mut text = it.art.join("\n");
                if ui.add(egui::TextEdit::multiline(&mut text).code_editor().desired_rows(6).desired_width(f32::INFINITY)).changed() {
                    it.art = text.lines().map(|l| l.to_string()).collect();
                }
            }
        }
        "line" | "arrow" => {
            section(ui, "END POINT");
            let mut to = it.to.unwrap_or([0.8, 0.5]);
            slider_reset(ui, "End X", &mut to[0], 0.0..=1.0, 0.8, "", 2);
            slider_reset(ui, "End Y", &mut to[1], 0.0..=1.0, 0.5, "", 2);
            it.to = Some(to);
            slider_reset(ui, "Thickness", &mut it.thickness, 1.0..=20.0, 4.0, "px", 1);
            slider_reset(ui, "Wobble", &mut it.wobble, 0.0..=30.0, 5.0, "", 1);
        }
        _ => {}
    }
}

fn color_tab(ui: &mut egui::Ui, it: &mut Item) {
    color_hex(ui, "Primary color", &mut it.color);
    if it.kind == "text" || it.kind == "pie_chart" {
        color_hex(ui, "Highlight / accent", &mut it.highlight_color);
        if it.kind == "text" {
            color_hex(ui, "Highlight text", &mut it.highlight_text);
        }
    }
    ui.add_space(4.0);
    // Quick color swatches
    ui.horizontal_wrapped(|ui| {
        for hex_s in ["#f7f6f1", "#fbbf24", "#f97316", "#dc2626", "#2563eb", "#22d3ee", "#10b981", "#ec4899", "#1e293b"] {
            let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
            ui.painter().rect_filled(rect, 4.0, directr_color(hex_s));
            if it.color.eq_ignore_ascii_case(hex_s) {
                ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.5, ACCENT), egui::StrokeKind::Outside);
            }
            if resp.clicked() {
                it.color = hex_s.into();
            }
        }
    });
}

fn moves_tab(ui: &mut egui::Ui, it: &mut Item, scene_dur: f32) {
    section(ui, "ENTRANCE ANIMATION");
    ui.horizontal_wrapped(|ui| {
        for (v, n) in [("none", "None"), ("pop_in", "Pop in"), ("fade_in", "Fade in"), ("slide_in", "Slide in"), ("typewriter", "Typewriter")] {
            if chip(ui, n, it.anim == v) {
                it.anim = v.into();
            }
        }
    });
    slider_reset(ui, "Entrance duration", &mut it.dur, 0.05..=4.0, 0.5, "s", 2);

    section(ui, "CONTINUOUS ACTION");
    ui.horizontal_wrapped(|ui| {
        for (v, n) in [("none", "Still"), ("head_tilt", "Head tilt"), ("talking", "Talking"), ("nod", "Nod"), ("shrug", "Shrug"), ("sway", "Sway"), ("walk", "Walk"), ("run", "Run"), ("jump", "Jump"), ("wave", "Wave"), ("point", "Point"), ("slump", "Slump"), ("victory", "Victory"), ("float", "Float"), ("spin", "Spin")] {
            if chip(ui, n, it.action == v) {
                it.action = v.into();
            }
        }
    });

    section(ui, "TIMING IN SHOT");
    slider_reset(ui, "Start", &mut it.start, 0.0..=scene_dur, 0.0, "s", 2);
    let mut has_end = it.end.is_some();
    if ui.checkbox(&mut has_end, "End before shot finishes").changed() {
        it.end = has_end.then_some(scene_dur);
    }
    if let Some(e) = &mut it.end {
        slider_reset(ui, "End", e, (it.start + 0.05)..=scene_dur.max(it.start + 0.06), scene_dur, "s", 2);
    }

    if !matches!(it.kind.as_str(), "line" | "arrow") {
        let mut mv = it.to.is_some();
        if ui.checkbox(&mut mv, "Motion path (A → B)").changed() {
            it.to = mv.then_some([(it.at[0] + 0.25).min(1.0), it.at[1]]);
        }
    }
}

fn blend_tab(ui: &mut egui::Ui, it: &mut Item, j: usize, n: usize, act: &mut i32) {
    let mut op = it.opacity * 100.0;
    if slider_reset(ui, "Opacity", &mut op, 0.0..=100.0, 100.0, "%", 0) {
        it.opacity = op / 100.0;
    }
    section(ui, "BLEND MODE");
    ui.horizontal_wrapped(|ui| {
        for (v, lbl) in [("normal", "Normal"), ("multiply", "Multiply"), ("screen", "Screen"), ("add", "Add"), ("overlay", "Overlay")] {
            if chip(ui, lbl, it.blend == v) {
                it.blend = v.into();
            }
        }
    });
    section(ui, "LAYER ORDER & ACTIONS");
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(j + 1 < n, egui::Button::new("Bring forward")).clicked() {
            *act = 1;
        }
        if ui.add_enabled(j > 0, egui::Button::new("Send back")).clicked() {
            *act = 2;
        }
        if ui.button("Duplicate").clicked() {
            *act = 3;
        }
        if ui.button(RichText::new("Delete").color(DANGER_TEXT)).clicked() {
            *act = 4;
        }
    });
}
