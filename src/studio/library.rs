//! Left icon rail + Dinoctor action strip + contextual asset/directing library.
use crate::app::{LayerTab, LeftView, MediaAsset, Mode, PropTarget, Sel, Studio};
use crate::icons::{self, VecIcon};
use crate::theme::*;
use directr::data::{palette_char, sprite, SPRITE_NAMES};
use directr::scene::{Audio, Bg, CamKeyframe, Item, Scene};
use directr::styles::{style_by_id, ART_STYLES, CAMERA_PRESETS, LIGHT_PRESETS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind};

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title).small().strong().color(MUTED));
}

fn rail_btn(ui: &mut egui::Ui, icon: VecIcon, label: &str, active: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 46.0), Sense::click());
    let (fill, stroke, txt_col) = if active {
        (GOLD_FILL, Stroke::new(1.1, ACCENT), GOLD_TEXT)
    } else if resp.hovered() {
        (BG3, Stroke::new(1.0, BORDER), TEXT)
    } else {
        (Color32::TRANSPARENT, Stroke::NONE, MUTED)
    };
    ui.painter().rect(rect, 7.0, fill, stroke, StrokeKind::Inside);
    icons::paint(ui.painter(), pos2(rect.center().x, rect.top() + 16.0), 15.0, icon, txt_col);
    ui.painter().text(pos2(rect.center().x, rect.bottom() - 10.0), Align2::CENTER_CENTER, label, FontId::proportional(9.5), txt_col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn tool_btn(ui: &mut egui::Ui, icon: VecIcon, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(45.0, 42.0), Sense::click());
    let (fill, stroke, txt_col) = if active {
        (GOLD_FILL, Stroke::new(1.0, Color32::from_rgb(176, 132, 28)), GOLD_TEXT)
    } else if resp.hovered() {
        (BG3, Stroke::NONE, TEXT)
    } else {
        (BG2, Stroke::NONE, MUTED)
    };
    ui.painter().rect(rect, 7.0, fill, stroke, StrokeKind::Inside);
    icons::paint(ui.painter(), pos2(rect.center().x, rect.top() + 15.0), 14.0, icon, txt_col);
    ui.painter().text(pos2(rect.center().x, rect.bottom() - 8.5), Align2::CENTER_CENTER, label, FontId::proportional(9.5), txt_col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

impl Studio {
    pub fn left_rail_and_panel(&mut self, ui: &mut egui::Ui) {
        // 1. Far-left 64px icon rail
        egui::Panel::left("rail")
            .exact_size(64.0)
            .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::symmetric(5, 10)))
            .show(ui, |ui| {
                for (v, icon, name) in [
                    (LeftView::Style, VecIcon::Style, "Style"),
                    (LeftView::Media, VecIcon::Media, "Media"),
                    (LeftView::Samples, VecIcon::Samples, "Samples"),
                    (LeftView::Background, VecIcon::Backdrop, "Backdrop"),
                    (LeftView::People, VecIcon::People, "People"),
                    (LeftView::Objects, VecIcon::Objects, "Objects"),
                ] {
                    if rail_btn(ui, icon, name, self.left_view == v) {
                        self.left_view = v;
                    }
                    ui.add_space(2.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if rail_btn(ui, VecIcon::Agent, "AI", self.ai_connect_open) {
                        self.ai_connect_open = !self.ai_connect_open;
                    }
                    ui.add_space(2.0);
                    if rail_btn(ui, VecIcon::Learn, "Learn", false) {
                        self.mode = Mode::Learn;
                    }
                });
            });

        // 2. Left workspace panel with top Action Strip + dynamic body
        egui::Panel::left("library")
            .resizable(true)
            .default_size(348.0)
            .size_range(310.0..=440.0)
            .frame(Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(Margin::same(10)))
            .show(ui, |ui| {
                // Dinoctor 7-tool Action Strip
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (v, icon, name) in [
                        (LeftView::Effects, VecIcon::Effects, "Effects"),
                        (LeftView::Camera, VecIcon::Camera, "Camera"),
                        (LeftView::Light, VecIcon::Light, "Light"),
                        (LeftView::Path, VecIcon::Path, "Path"),
                        (LeftView::Action, VecIcon::Action, "Action"),
                        (LeftView::Voice, VecIcon::Voice, "Voice"),
                        (LeftView::Text, VecIcon::Text, "Text"),
                    ] {
                        if tool_btn(ui, icon, name, self.left_view == v) {
                            self.left_view = v;
                            match v {
                                LeftView::Camera => self.prop_target = PropTarget::Camera,
                                LeftView::Light => self.prop_target = PropTarget::Light,
                                _ => {}
                            }
                        }
                    }
                });
                ui.add_space(4.0);
                ui.separator();

                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.left_view {
                    LeftView::Style => self.tab_style(ui),
                    LeftView::Media => self.tab_media(ui),
                    LeftView::Samples => self.tab_samples(ui),
                    LeftView::Background => self.tab_background(ui),
                    LeftView::People => self.tab_people(ui),
                    LeftView::Objects => self.tab_objects(ui),
                    LeftView::Effects => self.tab_effects(ui),
                    LeftView::Camera => self.tab_camera(ui),
                    LeftView::Light => self.tab_light(ui),
                    LeftView::Path => self.tab_path(ui),
                    LeftView::Action => self.tab_action(ui),
                    LeftView::Voice => self.tab_voice(ui),
                    LeftView::Text => self.tab_text(ui),
                });
            });
    }

    fn tab_style(&mut self, ui: &mut egui::Ui) {
        section(ui, "ART STYLES  (12 worlds)");
        ui.label(RichText::new("Each style sets the stage backdrop, lighting mood, shadows, and typography.").small().color(MUTED));
        ui.add_space(4.0);
        for st in ART_STYLES {
            let active = self.proj.video.style == st.id;
            let stroke = if active { Stroke::new(1.5, ACCENT) } else { Stroke::new(1.0, BORDER) };
            let fill = if active { GOLD_FILL } else { BG2 };
            let resp = Frame::new().fill(fill).stroke(stroke).corner_radius(8.0).inner_margin(9.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    // Color swatch pill
                    let (sw, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                    let top = directr_color(st.bg_top);
                    let bot = directr_color(st.bg_bot);
                    let hl = directr_color(st.highlight_bg);
                    ui.painter().rect_filled(sw, 5.0, bot);
                    ui.painter().rect_filled(Rect::from_min_size(sw.min, vec2(26.0, 12.0)), 4.0, top);
                    ui.painter().circle_filled(sw.right_bottom() - vec2(6.0, 6.0), 4.0, hl);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(st.name).strong().color(if active { GOLD_TEXT } else { TEXT }));
                            ui.label(RichText::new(st.badge).small().color(ORANGE));
                        });
                        ui.label(RichText::new(st.desc).small().color(MUTED));
                    });
                });
            }).response.interact(Sense::click());
            if resp.clicked() {
                self.apply_world_style(st.id);
            }
            ui.add_space(3.0);
        }
    }

    fn tab_media(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Import files").clicked() {
                if let Some(files) = rfd::FileDialog::new().add_filter("Media (PNG, JPG, WAV)", &["png", "jpg", "jpeg", "wav"]).pick_files() {
                    for f in files {
                        self.import_media_path(f);
                    }
                }
            }
            if ui.button("Import a folder").clicked() {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    if let Ok(rd) = std::fs::read_dir(dir) {
                        for entry in rd.flatten() {
                            let p = entry.path();
                            if p.is_file() {
                                self.import_media_path(p);
                            }
                        }
                    }
                }
            }
            if ui.button("+ Folder").clicked() {
                let name = format!("Bin {}", self.media_bins.len() + 1);
                self.media_bins.push(name.clone());
                self.active_bin = name;
            }
        });

        ui.add_space(6.0);
        // Subtle recessed dropzone
        Frame::new().fill(BG0).stroke(Stroke::new(1.0, BORDER)).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Drop PNG/JPG images or WAV audio anywhere in Directr, or click an imported item below to add it to this shot.").small().color(MUTED));
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for bin in self.media_bins.clone() {
                if chip(ui, &bin, self.active_bin == bin) {
                    self.active_bin = bin;
                }
            }
        });

        ui.add_space(6.0);
        let assets: Vec<MediaAsset> = self.media_assets.iter().filter(|a| a.folder == self.active_bin).cloned().collect();
        if assets.is_empty() {
            section(ui, "QUICK MEDIA ACTIONS");
            if ui.add_sized([ui.available_width(), 32.0], egui::Button::new("＋  Image as new Ken Burns shot")).clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                    self.import_media_path(f.clone());
                    let sc = Scene {
                        duration: 4.5,
                        bg: Some(Bg::One("blank".into())),
                        camera: "push_in".into(),
                        camera_amount: 0.25,
                        transition: "crossfade".into(),
                        item: vec![Item { kind: "image".into(), file: f.to_string_lossy().into(), w: 1.0, shadow: false, ..Item::default() }],
                        ..Scene::default()
                    };
                    self.add_scene(sc);
                }
            }
            if ui.add_sized([ui.available_width(), 32.0], egui::Button::new("＋  Image as Polaroid card")).clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                    self.import_media_path(f.clone());
                    self.add_item(Item {
                        kind: "image".into(),
                        file: f.to_string_lossy().into(),
                        w: 0.34,
                        rotation: 9.0,
                        frame_style: "polaroid".into(),
                        text: "Evidence".into(),
                        anim: "pop_in".into(),
                        shadow: true,
                        catch_light: true,
                        ..Item::default()
                    });
                }
            }
            if ui.add_sized([ui.available_width(), 32.0], egui::Button::new("＋  Audio (WAV) on Voice lane")).clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("WAV audio", &["wav"]).pick_file() {
                    self.import_media_path(f.clone());
                    let label = f.file_name().map_or("Voice".into(), |n| n.to_string_lossy().to_string());
                    self.proj.audio.push(Audio { file: f.to_string_lossy().into(), start: self.t, volume: 1.0, lane: "voice".into(), label, ..Audio::default() });
                    self.sel = Sel::Audio(self.proj.audio.len() - 1);
                }
            }
        } else {
            let cols = 3;
            let cell_w = ((ui.available_width() - 16.0) / cols as f32).max(76.0);
            egui::Grid::new("media_grid").num_columns(cols).spacing([6.0, 6.0]).show(ui, |ui| {
                for (idx, a) in assets.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(vec2(cell_w, cell_w * 0.62), Sense::click());
                    ui.painter().rect_filled(rect, 6.0, if resp.hovered() { BG3 } else { BG2 });
                    ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0, if resp.hovered() { ACCENT } else { BORDER }), StrokeKind::Inside);
                    if !a.is_audio {
                        if let Some(tex) = self.media_thumb_tex(ui.ctx(), &a.path) {
                            ui.painter().image(tex.id(), rect.shrink(2.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                        }
                    } else {
                        ui.painter().text(rect.center() - vec2(0.0, 6.0), Align2::CENTER_CENTER, "♪ WAV", FontId::proportional(13.0), AUDIO_WAVE);
                    }
                    let short: String = a.name.chars().take(13).collect();
                    let label_rect = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 16.0), rect.max);
                    ui.painter().rect_filled(label_rect, 3.0, Color32::from_black_alpha(175));
                    ui.painter().text(label_rect.left_center() + vec2(4.0, 0.0), Align2::LEFT_CENTER, short, FontId::proportional(9.5), TEXT);
                    if resp.clicked() {
                        if a.is_audio {
                            self.proj.audio.push(Audio { file: a.path.to_string_lossy().into(), start: self.t, volume: 1.0, lane: "voice".into(), label: a.name.clone(), ..Audio::default() });
                            self.sel = Sel::Audio(self.proj.audio.len() - 1);
                        } else {
                            self.add_item(Item { kind: "image".into(), file: a.path.to_string_lossy().into(), w: 0.40, anim: "pop_in".into(), shadow: true, catch_light: true, ..Item::default() });
                        }
                    }
                    if idx % cols == cols - 1 {
                        ui.end_row();
                    }
                }
            });
        }
    }

    fn import_media_path(&mut self, p: std::path::PathBuf) {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let is_audio = ext == "wav";
        if !is_audio && !matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
            return;
        }
        let name = p.file_name().map_or("asset".into(), |n| n.to_string_lossy().to_string());
        if !self.media_assets.iter().any(|a| a.path == p) {
            self.media_assets.push(MediaAsset { path: p, name, folder: self.active_bin.clone(), is_audio });
        }
    }

    fn media_thumb_tex(&mut self, ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
        let key = path.to_string_lossy().to_string();
        if let Some(t) = self.media_thumbs.get(&key) {
            return Some(t.clone());
        }
        let img = image::open(path).ok()?.thumbnail(160, 100).to_rgba8();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let ci = egui::ColorImage::from_rgba_unmultiplied([w, h], &img.into_raw());
        let tex = ctx.load_texture(format!("media_thumb_{key}"), ci, egui::TextureOptions::LINEAR);
        self.media_thumbs.insert(key, tex.clone());
        Some(tex)
    }

    fn tab_samples(&mut self, ui: &mut egui::Ui) {
        section(ui, "READY-MADE SHOT SAMPLES  (click to insert)");
        let samples: [(&str, &str, Item); 6] = [
            ("Polaroid Evidence Card", "Tilted framed photo with caption", Item { kind: "rect".into(), at: [0.64, 0.48], w: 0.26, h: 0.42, rotation: 11.0, color: "#1e293b".into(), frame_style: "polaroid".into(), text: "Casino".into(), anim: "pop_in".into(), shadow: true, ..Item::default() }),
            ("Red-Pill Headline", "Documentary date + highlight box", Item { kind: "text".into(), text: "2007 [OHIO]".into(), at: [0.38, 0.50], size: 10.5, font: "bold".into(), color: "#f7f6f1".into(), highlight_color: "#dc2626".into(), highlight_text: "#ffffff".into(), anim: "pop_in".into(), shadow: true, ..Item::default() }),
            ("Animated Pie Chart", "Sweeping 3-slice breakdown", Item { kind: "pie_chart".into(), at: [0.5, 0.52], r: 0.16, color: "#dc2626".into(), highlight_color: "#2563eb".into(), anim: "pop_in".into(), dur: 1.0, shadow: true, ..Item::default() }),
            ("Rising Bar Chart", "5-bar growth visual", Item { kind: "bar_chart".into(), at: [0.5, 0.54], w: 0.46, h: 0.36, color: "#f97316".into(), anim: "pop_in".into(), dur: 0.9, shadow: true, ..Item::default() }),
            ("Magnifying Glass", "Live pixel zoom lens over scene", Item { kind: "magnifying_glass".into(), at: [0.46, 0.48], to: Some([0.62, 0.52]), r: 0.10, color: "#f7f6f1".into(), shadow: true, ..Item::default() }),
            ("Taped Paper Note", "Cutout card with masking tape", Item { kind: "rect".into(), at: [0.5, 0.5], w: 0.34, h: 0.24, rotation: -4.0, color: "#fef3c7".into(), frame_style: "taped".into(), anim: "pop_in".into(), shadow: true, ..Item::default() }),
        ];
        for (title, sub, it) in samples {
            if sample_card(ui, title, sub) {
                self.add_item(it);
            }
        }
        section(ui, "FULL MULTI-SHOT PROJECTS");
        if gold_button(ui, "Browse Project Templates…", vec2(ui.available_width(), 32.0)).clicked() {
            self.templates_open = true;
        }
    }

    fn tab_background(&mut self, ui: &mut egui::Ui) {
        let i = self.target_scene();
        section(ui, &format!("SCENE {} BACKDROP", i + 1));
        ui.horizontal_wrapped(|ui| {
            for (id, name) in [("studio", "Style World"), ("day", "Day Sky"), ("sunset", "Sunset"), ("night", "Midnight"), ("paper", "Archival Paper"), ("blank", "Pure Dark")] {
                let active = matches!(&self.proj.scenes[i].bg, Some(Bg::One(s)) if s == id);
                if chip(ui, name, active) {
                    self.proj.scenes[i].bg = Some(Bg::One(id.into()));
                }
            }
        });
        section(ui, "FLOOR / STAGE GROUND");
        let mut has = self.proj.scenes[i].ground.is_some();
        if ui.checkbox(&mut has, "Show studio floor").changed() {
            self.proj.scenes[i].ground = has.then_some(0.84);
        }
        if let Some(g) = &mut self.proj.scenes[i].ground {
            slider_reset(ui, "Horizon height", g, 0.40..=0.96, 0.84, "", 2);
        }
    }

    fn tab_people(&mut self, ui: &mut egui::Ui) {
        if gold_button(ui, "Open Sprite & Character Customizer…", vec2(ui.available_width(), 30.0)).clicked() {
            self.open_customizer_for_selection();
        }
        ui.add_space(4.0);
        if ui.add_sized([ui.available_width(), 28.0], egui::Button::new("Rig & Pose Bones (IK / Keyframes) ->")).clicked() {
            self.layer_tab = LayerTab::Rig;
            self.prop_target = PropTarget::Layer;
            self.show_rig_gizmos = true;
        }
        section(ui, "ARTICULATED CHARACTERS");
        let chars = [
            ("Man in suit", "executive", "#1e293b", "head_tilt"),
            ("Detective", "detective", "#1f2937", "sway"),
            ("Presenter", "presenter", "#2563eb", "wave"),
            ("Silhouette", "silhouette", "#0f172a", "sway"),
            ("Dino Director", "dino_director", "#fbbf24", "head_tilt"),
        ];
        for (name, id, col, act) in chars {
            if sample_card(ui, name, &format!("Action: {act} · customizable wardrobe & features")) {
                self.add_item(Item {
                    kind: "character".into(),
                    sprite: id.into(),
                    at: [0.5, 0.84],
                    size: 1.15,
                    color: col.into(),
                    anim: "pop_in".into(),
                    action: act.into(),
                    shadow: true,
                    catch_light: true,
                    ..Item::default()
                });
            }
        }
        section(ui, "PIXEL SPRITES  (click to add, or edit pixels)");
        ui.horizontal_wrapped(|ui| {
            for &name in SPRITE_NAMES {
                let (rect, resp) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::click());
                ui.painter().rect_filled(rect, 7.0, if resp.hovered() { BG3 } else { BG2 });
                paint_sprite(ui, rect.shrink(12.0), name);
                ui.painter().text(rect.center_bottom() - vec2(0.0, 4.0), Align2::CENTER_BOTTOM, name, FontId::proportional(10.0), MUTED);
                if resp.clicked() {
                    let at = if name == "cloud" { [0.3, 0.28] } else { [0.5, 0.82] };
                    self.add_item(Item { kind: "sprite".into(), sprite: name.into(), at, size: 7.0, color: "#4a7bd0".into(), anim: "pop_in".into(), ..Item::default() });
                }
            }
        });
    }

    fn tab_objects(&mut self, ui: &mut egui::Ui) {
        if gold_button(ui, "＋ Pen Tool: Draw Freeform Vector Shape", vec2(ui.available_width(), 30.0)).clicked() {
            self.add_item(Item {
                kind: "pen".into(),
                color: "#fbbf24".into(),
                highlight_color: "#f7f6f1".into(),
                thickness: 3.5,
                closed: true,
                points: vec![[0.42, 0.35], [0.58, 0.35], [0.55, 0.56]],
                anim: "pop_in".into(),
                shadow: true,
                ..Item::default()
            });
            self.pen_draw_mode = true;
            self.mask_edit_mode = false;
            self.say("Pen Tool active: click on stage to add points, drag yellow dots, Esc when done");
        }
        section(ui, "DOCUMENTARY OBJECTS & SHAPES");
        let objs: [(&str, &str, Item); 8] = [
            ("Polaroid Frame", "Tilted framed card", Item { kind: "rect".into(), w: 0.25, h: 0.40, rotation: 10.0, color: "#1e293b".into(), frame_style: "polaroid".into(), text: "Evidence".into(), anim: "pop_in".into(), shadow: true, ..Item::default() }),
            ("Pie Chart", "Animated sweeping breakdown", Item { kind: "pie_chart".into(), r: 0.16, color: "#dc2626".into(), highlight_color: "#2563eb".into(), anim: "pop_in".into(), dur: 1.0, ..Item::default() }),
            ("Bar Chart", "Animated rising bars", Item { kind: "bar_chart".into(), w: 0.46, h: 0.36, color: "#f97316".into(), anim: "pop_in".into(), dur: 0.9, ..Item::default() }),
            ("Magnifying Glass", "Live zoom lens", Item { kind: "magnifying_glass".into(), at: [0.45, 0.48], to: Some([0.65, 0.48]), r: 0.09, color: "#f7f6f1".into(), ..Item::default() }),
            ("Arrow Callout", "Directional pointer", Item { kind: "arrow".into(), at: [0.22, 0.65], to: Some([0.75, 0.38]), thickness: 4.0, wobble: 4.0, color: "#fbbf24".into(), ..Item::default() }),
            ("Wobbly Line", "Hand-drawn accent path", Item { kind: "line".into(), at: [0.15, 0.6], to: Some([0.85, 0.6]), thickness: 4.0, wobble: 8.0, color: "#22d3ee".into(), ..Item::default() }),
            ("Circle Glow", "Spot/highlight circle", Item { kind: "circle".into(), r: 0.08, color: "#fbbf24".into(), anim: "pop_in".into(), ..Item::default() }),
            ("Lower-Third Box", "Dark editorial banner", Item { kind: "rect".into(), at: [0.5, 0.88], w: 0.86, h: 0.13, color: "#0b0b0e".into(), frame_style: "rounded".into(), opacity: 0.85, anim: "slide_in".into(), ..Item::default() }),
        ];
        for (name, sub, it) in objs {
            if sample_card(ui, name, sub) {
                self.add_item(it);
            }
        }
    }

    fn tab_camera(&mut self, ui: &mut egui::Ui) {
        let i = self.target_scene();
        section(ui, &format!("CAMERA MOVE · SHOT {}", i + 1));
        for cam in CAMERA_PRESETS {
            let active = self.proj.scenes[i].camera == cam.id && self.proj.scenes[i].keyframes.is_empty();
            let resp = Frame::new()
                .fill(if active { GOLD_FILL } else { BG2 })
                .stroke(Stroke::new(1.0, if active { ACCENT } else { BORDER }))
                .corner_radius(7.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(cam.name).strong().color(if active { GOLD_TEXT } else { TEXT }));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(cam.feeling).small().color(ORANGE));
                        });
                    });
                    ui.label(RichText::new(cam.desc).small().color(MUTED));
                })
                .response
                .interact(Sense::click());
            if resp.clicked() {
                self.proj.scenes[i].camera = cam.id.into();
                self.proj.scenes[i].keyframes.clear();
            }
            ui.add_space(2.0);
        }
        ui.add_space(4.0);
        slider_reset(ui, "Move strength", &mut self.proj.scenes[i].camera_amount, 0.0..=1.0, 0.25, "", 2);
        slider_reset(ui, "Camera roll", &mut self.proj.scenes[i].camera_rotation, -30.0..=30.0, 0.0, "°", 1);
        if ui.button("◆ Add camera keyframe at playhead").clicked() {
            let v = directr::scene::view(&self.proj, self.t);
            let sc = &mut self.proj.scenes[v.idx];
            sc.keyframes.push(CamKeyframe { time: v.st, x: 0.0, y: 0.0, zoom: v.z, rotation: sc.camera_rotation });
            self.say("Added camera keyframe");
        }
    }

    fn tab_light(&mut self, ui: &mut egui::Ui) {
        let i = self.target_scene();
        section(ui, "INTERACTIVE LIGHTING  (drag sun on preview)");
        ui.horizontal_wrapped(|ui| {
            for lp in LIGHT_PRESETS {
                let active = self.proj.scenes[i].light == lp.id;
                if chip(ui, lp.name, active) {
                    let sc = &mut self.proj.scenes[i];
                    sc.light = lp.id.into();
                    sc.light_pos = lp.pos;
                    sc.light_color = lp.color.into();
                    sc.light_intensity = lp.intensity;
                    sc.light_ambient = lp.ambient;
                    sc.light_radius = lp.radius;
                    sc.light_pattern = lp.pattern.into();
                    self.prop_target = PropTarget::Light;
                }
            }
        });
        ui.add_space(6.0);
        let sc = &mut self.proj.scenes[i];
        slider_reset(ui, "Light intensity", &mut sc.light_intensity, 0.0..=1.8, 0.95, "", 2);
        slider_reset(ui, "Ambient shadow fill", &mut sc.light_ambient, 0.05..=1.0, 0.42, "", 2);
        slider_reset(ui, "Beam radius", &mut sc.light_radius, 0.2..=1.5, 0.78, "", 2);
    }

    fn tab_path(&mut self, ui: &mut egui::Ui) {
        section(ui, "MOTION PATH");
        if let Sel::Item(i, j) = self.sel {
            if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                let it = &mut self.proj.scenes[i].item[j];
                ui.label(RichText::new(format!("Editing path for: {}", it.display_name(j))).color(GOLD_TEXT));
                let mut mv = it.to.is_some();
                if ui.checkbox(&mut mv, "Move from A to B across scene").changed() {
                    it.to = mv.then_some([(it.at[0] + 0.25).min(0.95), it.at[1]]);
                }
                if let Some(to) = &mut it.to {
                    slider_reset(ui, "Target X", &mut to[0], -0.2..=1.2, 0.7, "", 2);
                    slider_reset(ui, "Target Y", &mut to[1], -0.2..=1.2, 0.5, "", 2);
                    ui.label(RichText::new("Tip: Drag the orange target diamond directly on the preview!").small().color(MUTED));
                }
                return;
            }
        }
        ui.label(RichText::new("Select any layer in the preview or timeline to give it a motion path, or add an animated Arrow / Line below.").color(MUTED));
        ui.add_space(6.0);
        if ui.button("＋ Add Wobbly Path Line").clicked() {
            self.add_item(Item { kind: "line".into(), at: [0.15, 0.6], to: Some([0.85, 0.6]), thickness: 4.0, wobble: 8.0, color: "#fbbf24".into(), ..Item::default() });
        }
        if ui.button("＋ Add Animated Arrow").clicked() {
            self.add_item(Item { kind: "arrow".into(), at: [0.22, 0.65], to: Some([0.78, 0.35]), thickness: 4.0, wobble: 4.0, color: "#fbbf24".into(), ..Item::default() });
        }
    }

    fn tab_action(&mut self, ui: &mut egui::Ui) {
        section(ui, "BODY & LAYER ACTIONS");
        if let Sel::Item(i, j) = self.sel {
            if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                let it = &mut self.proj.scenes[i].item[j];
                ui.label(RichText::new(format!("Selected: {}", it.display_name(j))).color(GOLD_TEXT));
                section(ui, "ENTRANCE");
                ui.horizontal_wrapped(|ui| {
                    for (id, n) in [("none", "None"), ("pop_in", "Pop in"), ("fade_in", "Fade in"), ("slide_in", "Slide in"), ("typewriter", "Typewriter")] {
                        if chip(ui, n, it.anim == id) {
                            it.anim = id.into();
                        }
                    }
                });
                section(ui, "CONTINUOUS / BODY MOVE");
                ui.horizontal_wrapped(|ui| {
                    for (id, n) in [
                        ("none", "Still"),
                        ("head_tilt", "Head tilt"),
                        ("talking", "Talking"),
                        ("nod", "Nod"),
                        ("shrug", "Shrug"),
                        ("sway", "Sway"),
                        ("walk", "Walk"),
                        ("run", "Run"),
                        ("jump", "Jump"),
                        ("wave", "Wave"),
                        ("point", "Point"),
                        ("slump", "Slump"),
                        ("victory", "Victory"),
                        ("float", "Float"),
                        ("spin", "Spin"),
                    ] {
                        if chip(ui, n, it.action == id) {
                            it.action = id.into();
                        }
                    }
                });
                if it.kind == "character" {
                    ui.add_space(6.0);
                    if gold_button(ui, "Open Bone Rigging & IK Handles ->", vec2(ui.available_width(), 28.0)).clicked() {
                        self.layer_tab = LayerTab::Rig;
                        self.prop_target = PropTarget::Layer;
                        self.show_rig_gizmos = true;
                    }
                }
                return;
            }
        }
        ui.label(RichText::new("Select a character or layer to animate its entrance & body action.").color(MUTED));
    }

    fn tab_voice(&mut self, ui: &mut egui::Ui) {
        section(ui, "VOICE, MUSIC & SOUND DESIGN");
        self.draw_tts_card(ui, false);
        ui.add_space(6.0);
        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new("Open Sound & Script Studio")).clicked() {
            self.mode = Mode::SoundAndScript;
        }
        ui.add_space(4.0);
        for (lane, btn_label) in [("voice", "＋ Import Voiceover (WAV)"), ("music", "＋ Import Background Music (WAV)")] {
            if ui.add_sized([ui.available_width(), 32.0], egui::Button::new(btn_label)).clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("WAV audio", &["wav"]).pick_file() {
                    let label = f.file_name().map_or(lane.into(), |n| n.to_string_lossy().to_string());
                    self.proj.audio.push(Audio { file: f.to_string_lossy().into(), start: self.t, volume: if lane == "music" { 0.35 } else { 1.0 }, lane: lane.into(), label, ..Audio::default() });
                    self.sel = Sel::Audio(self.proj.audio.len() - 1);
                }
            }
        }
        ui.add_space(4.0);
        if ui.add_sized([ui.available_width(), 32.0], egui::Button::new("＋ Add Sound Effect…")).clicked() {
            self.sfx_picker_open = true;
        }
        if ui.add_sized([ui.available_width(), 32.0], egui::Button::new("★ Auto-place SFX on cuts & moves")).clicked() {
            self.auto_sfx();
        }
    }

    fn tab_text(&mut self, ui: &mut egui::Ui) {
        section(ui, "TEXT & CAPTIONS  (use [word] for highlight box)");
        let st = style_by_id(&self.proj.video.style);
        let presets: [(&str, &str, Item); 6] = [
            ("Documentary Highlight", "2007 [OHIO]", Item { kind: "text".into(), text: "2007 [OHIO]".into(), at: [0.5, 0.44], size: 10.5, font: "bold".into(), color: st.text_col.into(), highlight_color: st.highlight_bg.into(), highlight_text: st.highlight_fg.into(), anim: "pop_in".into(), shadow: true, ..Item::default() }),
            ("Big Idea Title", "THE [SECRET] PLAN", Item { kind: "text".into(), text: "THE [SECRET] PLAN".into(), at: [0.5, 0.36], size: 9.0, font: "bold".into(), color: st.text_col.into(), highlight_color: "#fbbf24".into(), highlight_text: "#07070a".into(), anim: "pop_in".into(), shadow: true, ..Item::default() }),
            ("Synced Caption", "Every word lands right on beat.", Item { kind: "text".into(), text: "Every word lands right on beat.".into(), at: [0.5, 0.88], size: 4.4, font: "sans".into(), color: "#f7f6f1".into(), anim: "fade_in".into(), dur: 0.3, shadow: true, ..Item::default() }),
            ("Typewriter Reveal", "NOBODY SAW IT COMING.", Item { kind: "text".into(), text: "NOBODY SAW IT COMING.".into(), at: [0.5, 0.50], size: 7.5, font: "mono".into(), color: "#fde68a".into(), anim: "typewriter".into(), dur: 1.5, shadow: true, ..Item::default() }),
            ("Editorial Serif", "Chapter One", Item { kind: "text".into(), text: "Chapter One".into(), at: [0.5, 0.48], size: 9.5, font: "serif".into(), color: st.text_col.into(), anim: "fade_in".into(), shadow: true, ..Item::default() }),
            ("Retro Pixel", "LEVEL UP", Item { kind: "text".into(), text: "LEVEL UP".into(), at: [0.5, 0.40], size: 8.0, font: "pixel".into(), color: "#fbbf24".into(), anim: "pop_in".into(), ..Item::default() }),
        ];
        for (name, sample, it) in presets {
            if sample_card(ui, name, sample) {
                self.add_item(it);
            }
        }
    }

    fn tab_effects(&mut self, ui: &mut egui::Ui) {
        let i = self.target_scene();
        section(ui, &format!("TRANSITION INTO SHOT {}", i + 1));
        ui.horizontal_wrapped(|ui| {
            for (m, n) in [("cut", "Cut"), ("fade", "Fade"), ("crossfade", "Crossfade"), ("wipe_left", "Wipe"), ("zoom_in", "Zoom in")] {
                if chip(ui, n, self.proj.scenes[i].transition == m) {
                    self.proj.scenes[i].transition = m.into();
                }
            }
        });
        section(ui, "QUICK LOOK OVERRIDE");
        ui.horizontal_wrapped(|ui| {
            for st in ART_STYLES {
                if chip(ui, st.name, self.proj.video.style == st.id) {
                    self.proj.video.style = st.id.into();
                }
            }
        });
        section(ui, "SOUND DESIGN");
        if ui.add_sized([ui.available_width(), 32.0], egui::Button::new("★ Auto-SFX on cuts & pops")).clicked() {
            self.auto_sfx();
        }
    }

    pub fn target_scene(&self) -> usize {
        match self.sel {
            Sel::Scene(i) | Sel::Item(i, _) if i < self.proj.scenes.len() => i,
            _ => self.cur_scene(),
        }
    }
}

fn sample_card(ui: &mut egui::Ui, title: &str, sub: &str) -> bool {
    let resp = Frame::new()
        .fill(BG2)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(7.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong().size(12.5).color(TEXT));
            ui.label(RichText::new(sub).small().color(MUTED));
        })
        .response
        .interact(Sense::click());
    if resp.hovered() {
        ui.painter().rect_stroke(resp.rect, 7.0, Stroke::new(1.0, ACCENT), StrokeKind::Inside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.add_space(3.0);
    resp.clicked()
}

pub fn directr_color(hex: &str) -> Color32 {
    let c = directr::canvas::hex(hex);
    Color32::from_rgb(c[0], c[1], c[2])
}

fn paint_sprite(ui: &mut egui::Ui, rect: Rect, name: &str) {
    let Some(art) = sprite(name) else { return };
    let (w, h) = (art.iter().map(|r| r.chars().count()).max().unwrap_or(1) as f32, art.len() as f32);
    let cell = (rect.width() / w).min(rect.height() / h);
    let o = rect.center() - vec2(w * cell, h * cell) / 2.0;
    for (y, row) in art.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let c = if ch == 'c' { Some([74, 123, 208]) } else { palette_char(ch) };
            if let Some(c) = c {
                let p = pos2(o.x + x as f32 * cell, o.y + y as f32 * cell);
                ui.painter().rect_filled(Rect::from_min_size(p, vec2(cell + 0.4, cell + 0.4)), 0.0, Color32::from_rgb(c[0], c[1], c[2]));
            }
        }
    }
}
