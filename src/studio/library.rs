//! Left panel: media, text, sprites, shapes, effects and the script-to-shots tool.
use crate::app::{Sel, Studio, Tab};
use crate::script;
use crate::theme::*;
use directr::data::{palette_char, sprite};
use directr::scene::{Audio, Bg, Item, Scene};
use eframe::egui::{self, pos2, vec2, Color32, Frame, Margin, Rect, RichText, Sense, Stroke};

/// Selectable pill button.
pub fn chip(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let b = egui::Button::new(RichText::new(label).color(if active { Color32::BLACK } else { TEXT })).fill(if active { ACCENT } else { BG2 });
    ui.add(b).clicked()
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title).small().strong().color(MUTED));
}

impl Studio {
    pub fn library_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("library").resizable(true).default_size(290.0).size_range(240.0..=420.0).frame(Frame::new().fill(BG1).inner_margin(Margin::same(10))).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (t, name) in [(Tab::Media, "Media"), (Tab::Text, "Text"), (Tab::Sprites, "Sprites"), (Tab::Shapes, "Shapes"), (Tab::Effects, "Effects"), (Tab::Script, "Script")] {
                    if chip(ui, name, self.tab == t) {
                        self.tab = t;
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.tab {
                Tab::Media => self.tab_media(ui),
                Tab::Text => self.tab_text(ui),
                Tab::Sprites => self.tab_sprites(ui),
                Tab::Shapes => self.tab_shapes(ui),
                Tab::Effects => self.tab_effects(ui),
                Tab::Script => self.tab_script(ui),
            });
        });
    }

    fn tab_media(&mut self, ui: &mut egui::Ui) {
        section(ui, "IMPORT");
        if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("＋  Image as new scene (Ken Burns)")).clicked() {
            if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                let sc = Scene {
                    duration: 5.0,
                    bg: Some(Bg::One("blank".into())),
                    camera: "push_in".into(),
                    camera_amount: 0.25,
                    transition: "crossfade".into(),
                    item: vec![Item { kind: "image".into(), file: f.to_string_lossy().into(), w: 1.0, ..Item::default() }],
                    ..Scene::default()
                };
                self.add_scene(sc);
            }
        }
        if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("＋  Image as layer in this scene")).clicked() {
            if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                self.add_item(Item { kind: "image".into(), file: f.to_string_lossy().into(), w: 0.4, anim: "pop_in".into(), ..Item::default() });
            }
        }
        if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("＋  Audio (WAV) at playhead")).clicked() {
            if let Some(f) = rfd::FileDialog::new().add_filter("WAV audio", &["wav"]).pick_file() {
                self.proj.audio.push(Audio { file: f.to_string_lossy().into(), start: self.t, volume: 1.0 });
                self.sel = Sel::Audio(self.proj.audio.len() - 1);
            }
        }
        ui.label(RichText::new("Tip: convert MP3 to WAV first; WAV is what the mixer reads.").small().color(MUTED));
        section(ui, "AUDIO TRACKS");
        if self.proj.audio.is_empty() {
            ui.label(RichText::new("None yet").color(MUTED));
        }
        for k in 0..self.proj.audio.len() {
            let name = std::path::Path::new(&self.proj.audio[k].file).file_name().map_or("audio".into(), |f| f.to_string_lossy().to_string());
            if ui.selectable_label(self.sel == Sel::Audio(k), format!("♪  {name}")).clicked() {
                self.sel = Sel::Audio(k);
            }
        }
    }

    fn tab_text(&mut self, ui: &mut egui::Ui) {
        section(ui, "TEXT STYLES  (click to add at the playhead)");
        let presets: [(&str, &str, Item); 6] = [
            ("Title", "YOUR TITLE", Item { kind: "text".into(), text: "YOUR TITLE".into(), at: [0.5, 0.42], size: 11.0, anim: "pop_in".into(), ..Item::default() }),
            ("Subtitle", "SUBTITLE", Item { kind: "text".into(), text: "SUBTITLE".into(), at: [0.5, 0.58], size: 5.0, color: "#b0d8ff".into(), anim: "fade_in".into(), ..Item::default() }),
            ("Caption", "CAPTION TEXT", Item { kind: "text".into(), text: "CAPTION TEXT".into(), at: [0.5, 0.88], size: 4.0, color: "#fff2b0".into(), anim: "fade_in".into(), dur: 0.3, ..Item::default() }),
            ("Typewriter", "TYPE IT OUT", Item { kind: "text".into(), text: "TYPE IT OUT".into(), at: [0.5, 0.5], size: 7.0, anim: "typewriter".into(), dur: 1.5, ..Item::default() }),
            ("Slide in", "SLIDE IN", Item { kind: "text".into(), text: "SLIDE IN".into(), at: [0.5, 0.3], size: 8.0, color: "#ff9ec7".into(), anim: "slide_in".into(), ..Item::default() }),
            ("Bounce", "BOUNCE", Item { kind: "text".into(), text: "BOUNCE".into(), at: [0.5, 0.35], size: 9.0, color: "#ffe066".into(), anim: "bounce".into(), ..Item::default() }),
        ];
        for (name, sample, it) in presets {
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
            ui.painter().rect_filled(rect, 8.0, if resp.hovered() { BG3 } else { BG2 });
            ui.painter().text(rect.left_center() + vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, sample, egui::FontId::monospace(15.0), directr_color(&it.color));
            ui.painter().text(rect.right_center() - vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, name, egui::FontId::proportional(12.0), MUTED);
            if resp.clicked() {
                self.add_item(it);
            }
        }
    }

    fn tab_sprites(&mut self, ui: &mut egui::Ui) {
        section(ui, "CHARACTERS & PROPS  (click to add)");
        ui.horizontal_wrapped(|ui| {
            for name in ["person", "dino", "tree", "house", "car", "cloud"] {
                let (rect, resp) = ui.allocate_exact_size(vec2(84.0, 84.0), Sense::click());
                ui.painter().rect_filled(rect, 8.0, if resp.hovered() { BG3 } else { BG2 });
                paint_sprite(ui, rect.shrink(12.0), name);
                ui.painter().text(rect.center_bottom() - vec2(0.0, 4.0), egui::Align2::CENTER_BOTTOM, name, egui::FontId::proportional(10.5), MUTED);
                if resp.clicked() {
                    let at = if matches!(name, "cloud") { [0.3, 0.3] } else { [0.5, 0.82] };
                    self.add_item(Item { kind: "sprite".into(), sprite: name.into(), at, size: 7.0, color: "#4a7bd0".into(), anim: "pop_in".into(), ..Item::default() });
                }
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("Draw your own: add any sprite, then edit its pixel art in the inspector.").small().color(MUTED));
    }

    fn tab_shapes(&mut self, ui: &mut egui::Ui) {
        section(ui, "SHAPES");
        let shapes = [
            ("Rectangle", Item { kind: "rect".into(), w: 0.3, h: 0.2, color: "#ff6b81".into(), anim: "pop_in".into(), ..Item::default() }),
            ("Circle", Item { kind: "circle".into(), r: 0.08, color: "#ffd46b".into(), anim: "pop_in".into(), ..Item::default() }),
            ("Wobbly line", Item { kind: "line".into(), at: [0.15, 0.6], to: Some([0.85, 0.6]), thickness: 4.0, wobble: 8.0, color: "#7fe0ff".into(), ..Item::default() }),
            ("Straight line", Item { kind: "line".into(), at: [0.15, 0.7], to: Some([0.85, 0.7]), thickness: 3.0, ..Item::default() }),
            ("Lower-third bar", Item { kind: "rect".into(), at: [0.5, 0.88], w: 0.9, h: 0.14, color: "#000000".into(), anim: "slide_in".into(), ..Item::default() }),
        ];
        for (name, it) in shapes {
            if ui.add_sized([ui.available_width(), 34.0], egui::Button::new(name)).clicked() {
                self.add_item(it);
            }
        }
    }

    fn tab_effects(&mut self, ui: &mut egui::Ui) {
        let i = match self.sel {
            Sel::Scene(i) | Sel::Item(i, _) => i,
            _ => self.cur_scene(),
        };
        ui.label(RichText::new(format!("Applies to Scene {}", i + 1)).color(ACCENT));
        section(ui, "CAMERA MOVE");
        ui.horizontal_wrapped(|ui| {
            for (m, n) in [("static", "Hold"), ("push_in", "Push in"), ("pull_out", "Pull back"), ("pan_left", "Pan left"), ("pan_right", "Pan right"), ("tilt_up", "Tilt up"), ("tilt_down", "Tilt down"), ("crash_zoom", "Crash zoom"), ("handheld", "Handheld"), ("shake", "Shake"), ("orbit", "Orbit")] {
                if chip(ui, n, self.proj.scenes[i].camera == m) {
                    self.proj.scenes[i].camera = m.into();
                }
            }
        });
        ui.add(egui::Slider::new(&mut self.proj.scenes[i].camera_amount, 0.0..=1.0).text("strength"));
        section(ui, "LIGHT");
        ui.horizontal_wrapped(|ui| {
            for (m, n) in [("day", "Day"), ("morning", "Morning"), ("sunset", "Sunset"), ("night", "Night"), ("moonlight", "Moonlight"), ("fire", "Fire"), ("neon", "Neon")] {
                if chip(ui, n, self.proj.scenes[i].light == m) {
                    self.proj.scenes[i].light = m.into();
                }
            }
        });
        section(ui, "BACKGROUND");
        ui.horizontal_wrapped(|ui| {
            for m in ["day", "sunset", "night", "paper", "blank"] {
                let active = matches!(&self.proj.scenes[i].bg, Some(Bg::One(s)) if s == m) || (m == "day" && self.proj.scenes[i].bg.is_none());
                if chip(ui, m, active) {
                    self.proj.scenes[i].bg = Some(Bg::One(m.into()));
                }
            }
        });
        section(ui, "TRANSITION IN");
        ui.horizontal_wrapped(|ui| {
            for (m, n) in [("cut", "Cut"), ("fade", "Fade from black"), ("crossfade", "Crossfade")] {
                if chip(ui, n, self.proj.scenes[i].transition == m) {
                    self.proj.scenes[i].transition = m.into();
                }
            }
        });
        section(ui, "LOOK (whole video)");
        ui.horizontal_wrapped(|ui| {
            for (m, n) in [("pixel", "Pixel"), ("sketch", "Sketch"), ("crt", "Retro CRT")] {
                if chip(ui, n, self.proj.video.style == m) {
                    self.proj.video.style = m.into();
                }
            }
        });
    }

    fn tab_script(&mut self, ui: &mut egui::Ui) {
        section(ui, "PASTE A SCRIPT, GET A SHOT LIST");
        ui.add(egui::TextEdit::multiline(&mut self.script).desired_rows(9).desired_width(f32::INFINITY).hint_text("One sentence = one shot.\nThe moon rose over the quiet town. Nobody saw it coming…"));
        ui.horizontal_wrapped(|ui| {
            for (k, m) in script::MOODS.iter().enumerate() {
                if chip(ui, m, self.script_mood == k) {
                    self.script_mood = k;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Voice").color(MUTED));
            for (k, (n, _)) in script::SPEEDS.iter().enumerate() {
                if chip(ui, n, self.script_speed == k) {
                    self.script_speed = k;
                }
            }
        });
        ui.checkbox(&mut self.script_vertical, "Vertical video (9:16, Shorts / Reels)");
        let empty = self.script.trim().is_empty();
        ui.horizontal(|ui| {
            if ui.add_enabled(!empty, egui::Button::new(RichText::new("Replace scenes").color(Color32::BLACK)).fill(ACCENT)).clicked() {
                self.apply_script(true);
            }
            if ui.add_enabled(!empty, egui::Button::new("Append")).clicked() {
                self.apply_script(false);
            }
        });
    }

    fn apply_script(&mut self, replace: bool) {
        let shots = script::shots(&self.script, self.script_mood, self.script_speed);
        if shots.is_empty() {
            return;
        }
        if self.script_vertical {
            self.proj.video.width = 1080;
            self.proj.video.height = 1920;
        }
        let n = shots.len();
        if replace {
            self.proj.scenes = shots;
            self.sel = Sel::Scene(0);
            self.t = 0.0;
        } else {
            self.proj.scenes.extend(shots);
        }
        self.say(format!("Added {n} shots"));
    }
}

fn directr_color(hex: &str) -> Color32 {
    let c = directr::canvas::hex(hex);
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Paint a built-in sprite scaled to fit `rect`.
fn paint_sprite(ui: &egui::Ui, rect: Rect, name: &str) {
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
    let _ = Stroke::NONE;
}
