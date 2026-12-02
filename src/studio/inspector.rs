//! Right panel: properties of the selected project / scene / item / audio track.
use crate::app::{Sel, Studio};
use crate::library::chip;
use crate::theme::*;
use directr::canvas::hex;
use directr::scene::{Bg, Item, Scene};
use eframe::egui::{self, Frame, Margin, RichText};

fn title(ui: &mut egui::Ui, s: &str) {
    ui.label(RichText::new(s).heading().color(ACCENT));
    ui.add_space(4.0);
}

fn label(ui: &mut egui::Ui, s: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(s).small().strong().color(MUTED));
}

fn color_hex(ui: &mut egui::Ui, h: &mut String) {
    let mut c = hex(h);
    if egui::color_picker::color_edit_button_srgb(ui, &mut c).changed() {
        *h = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    }
}

fn pick(ui: &mut egui::Ui, cur: &mut String, opts: &[(&str, &str)]) {
    ui.horizontal_wrapped(|ui| {
        for (v, n) in opts {
            if chip(ui, n, cur == v) {
                *cur = v.to_string();
            }
        }
    });
}

impl Studio {
    pub fn inspector_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("inspector").resizable(true).default_size(290.0).size_range(240.0..=420.0).frame(Frame::new().fill(BG1).inner_margin(Margin::same(12))).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.sel {
                Sel::Scene(i) if i < self.proj.scenes.len() => scene_ui(ui, &mut self.proj.scenes[i], i),
                Sel::Item(i, j) if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() => {
                    let n = self.proj.scenes[i].item.len();
                    let dur = self.proj.scenes[i].duration;
                    let mut act = 0; // 1 forward, 2 back, 3 duplicate, 4 delete
                    item_ui(ui, &mut self.proj.scenes[i].item[j], dur, j, n, &mut act);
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
                }
                Sel::Audio(k) if k < self.proj.audio.len() => {
                    title(ui, "Audio");
                    let a = &mut self.proj.audio[k];
                    ui.label(std::path::Path::new(&a.file).file_name().map_or(String::new(), |f| f.to_string_lossy().to_string()));
                    label(ui, "START (s)");
                    ui.add(egui::DragValue::new(&mut a.start).speed(0.05).range(0.0..=3600.0));
                    label(ui, "VOLUME");
                    ui.add(egui::Slider::new(&mut a.volume, 0.0..=1.5));
                    ui.add_space(8.0);
                    if ui.button("Delete track").clicked() {
                        self.delete_selected();
                    }
                }
                _ => self.project_ui(ui),
            });
        });
    }

    fn project_ui(&mut self, ui: &mut egui::Ui) {
        title(ui, "Project");
        label(ui, "RESOLUTION");
        ui.horizontal_wrapped(|ui| {
            for (w, h, n) in [(1280, 720, "720p"), (1920, 1080, "1080p"), (2560, 1440, "2K"), (3840, 2160, "4K"), (1080, 1920, "9:16"), (1080, 1080, "1:1")] {
                if chip(ui, n, self.proj.video.width == w && self.proj.video.height == h) {
                    self.proj.video.width = w;
                    self.proj.video.height = h;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.proj.video.width).range(16..=7680));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut self.proj.video.height).range(16..=4320));
        });
        label(ui, "FRAME RATE");
        ui.horizontal(|ui| {
            for f in [24, 30, 60] {
                if chip(ui, &format!("{f} fps"), self.proj.video.fps == f) {
                    self.proj.video.fps = f;
                }
            }
        });
        label(ui, "LOOK");
        pick(ui, &mut self.proj.video.style, &[("pixel", "Pixel"), ("sketch", "Sketch"), ("crt", "Retro CRT")]);
        ui.add_space(14.0);
        ui.label(RichText::new(format!("{} scenes · {:.1}s · {} audio tracks", self.proj.scenes.len(), self.total(), self.proj.audio.len())).color(MUTED));
        ui.add_space(8.0);
        ui.label(RichText::new("Select a scene, layer or audio clip on the timeline (or click it in the preview) to edit it.").small().color(MUTED));
        ui.add_space(14.0);
        label(ui, "SHORTCUTS");
        for s in ["Space  play / pause", "S  split at playhead", "Del  delete", "Ctrl+Z / Ctrl+Shift+Z  undo / redo", "Ctrl+D  duplicate", "Ctrl+S  save · Ctrl+E  export", "←/→  step one frame", "Ctrl+wheel  zoom timeline", "Alt  bypass snapping"] {
            ui.label(RichText::new(s).small().color(MUTED));
        }
    }
}

fn scene_ui(ui: &mut egui::Ui, sc: &mut Scene, i: usize) {
    title(ui, &format!("Scene {}", i + 1));
    label(ui, "DURATION (s)");
    ui.add(egui::DragValue::new(&mut sc.duration).speed(0.05).range(0.2..=600.0));
    label(ui, "BACKGROUND");
    let preset = match &sc.bg {
        Some(Bg::One(s)) if !s.starts_with('#') => s.clone(),
        None => "day".into(),
        _ => String::new(),
    };
    let mut p = preset.clone();
    pick(ui, &mut p, &[("day", "Day"), ("sunset", "Sunset"), ("night", "Night"), ("paper", "Paper"), ("blank", "Black")]);
    if p != preset {
        sc.bg = Some(Bg::One(p));
    }
    let (mut top, mut bot) = match &sc.bg {
        Some(Bg::Two([a, b])) => (a.clone(), b.clone()),
        Some(Bg::One(s)) if s.starts_with('#') => (s.clone(), s.clone()),
        _ => ("#6ec6ff".into(), "#d8f1ff".into()),
    };
    ui.horizontal(|ui| {
        ui.label("Custom gradient");
        let (a, b) = (top.clone(), bot.clone());
        color_hex(ui, &mut top);
        color_hex(ui, &mut bot);
        if top != a || bot != b {
            sc.bg = Some(Bg::Two([top.clone(), bot.clone()]));
        }
    });
    label(ui, "GROUND");
    let mut has = sc.ground.is_some();
    ui.horizontal(|ui| {
        if ui.checkbox(&mut has, "Floor").changed() {
            sc.ground = has.then_some(0.8);
        }
        if has {
            color_hex(ui, &mut sc.ground_color);
        }
    });
    if let Some(g) = &mut sc.ground {
        ui.add(egui::Slider::new(g, 0.3..=0.98).text("height"));
    }
    label(ui, "CAMERA");
    pick(ui, &mut sc.camera, &[("static", "Hold"), ("push_in", "Push in"), ("pull_out", "Pull back"), ("pan_left", "Pan ←"), ("pan_right", "Pan →"), ("tilt_up", "Tilt ↑"), ("tilt_down", "Tilt ↓"), ("crash_zoom", "Crash zoom"), ("handheld", "Handheld"), ("shake", "Shake"), ("orbit", "Orbit")]);
    ui.add(egui::Slider::new(&mut sc.camera_amount, 0.0..=1.0).text("strength"));
    label(ui, "LIGHT");
    pick(ui, &mut sc.light, &[("day", "Day"), ("morning", "Morning"), ("sunset", "Sunset"), ("night", "Night"), ("moonlight", "Moon"), ("fire", "Fire"), ("neon", "Neon")]);
    label(ui, "TRANSITION IN");
    pick(ui, &mut sc.transition, &[("cut", "Cut"), ("fade", "Fade"), ("crossfade", "Crossfade")]);
}

fn item_ui(ui: &mut egui::Ui, it: &mut Item, scene_dur: f32, j: usize, n: usize, act: &mut i32) {
    title(ui, &format!("{} layer", it.kind));
    match it.kind.as_str() {
        "text" => {
            label(ui, "TEXT");
            ui.add(egui::TextEdit::multiline(&mut it.text).desired_rows(2).desired_width(f32::INFINITY));
            label(ui, "SIZE");
            ui.add(egui::Slider::new(&mut it.size, 1.0..=30.0));
        }
        "sprite" => {
            label(ui, "SPRITE");
            pick(ui, &mut it.sprite, &[("person", "Person"), ("dino", "Dino"), ("tree", "Tree"), ("house", "House"), ("car", "Car"), ("cloud", "Cloud")]);
            label(ui, "SIZE");
            ui.add(egui::Slider::new(&mut it.size, 1.0..=30.0));
            let mut custom = !it.art.is_empty();
            if ui.checkbox(&mut custom, "Custom pixel art").changed() {
                it.art = if custom { directr::data::sprite(&it.sprite).map_or(vec!["cc".into(), "cc".into()], |a| a.iter().map(|s| s.to_string()).collect()) } else { vec![] };
            }
            if custom {
                let mut text = it.art.join("\n");
                ui.label(RichText::new("Letters are colors: c = layer color, o s w g y r n b k built in, . empty").small().color(MUTED));
                if ui.add(egui::TextEdit::multiline(&mut text).code_editor().desired_rows(8).desired_width(f32::INFINITY)).changed() {
                    it.art = text.lines().map(|l| l.to_string()).collect();
                }
            }
        }
        "rect" => {
            label(ui, "SIZE (fraction of frame)");
            ui.add(egui::Slider::new(&mut it.w, 0.01..=1.5).text("width"));
            ui.add(egui::Slider::new(&mut it.h, 0.01..=1.5).text("height"));
        }
        "circle" => {
            label(ui, "RADIUS");
            ui.add(egui::Slider::new(&mut it.r, 0.005..=0.8));
        }
        "line" => {
            label(ui, "END POINT");
            let mut to = it.to.unwrap_or([0.8, 0.5]);
            ui.add(egui::Slider::new(&mut to[0], 0.0..=1.0).text("x"));
            ui.add(egui::Slider::new(&mut to[1], 0.0..=1.0).text("y"));
            it.to = Some(to);
            ui.add(egui::Slider::new(&mut it.thickness, 1.0..=30.0).text("thickness"));
            ui.add(egui::Slider::new(&mut it.wobble, 0.0..=40.0).text("wobble"));
        }
        "image" => {
            label(ui, "IMAGE");
            ui.label(std::path::Path::new(&it.file).file_name().map_or(String::new(), |f| f.to_string_lossy().to_string()));
            if ui.button("Replace…").clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                    it.file = f.to_string_lossy().into();
                }
            }
            ui.add(egui::Slider::new(&mut it.w, 0.05..=3.0).text("width"));
        }
        _ => {}
    }
    if it.kind != "line" {
        label(ui, "POSITION");
        ui.add(egui::Slider::new(&mut it.at[0], -0.2..=1.2).text("x"));
        ui.add(egui::Slider::new(&mut it.at[1], -0.2..=1.2).text("y"));
        let mut mv = it.to.is_some();
        if ui.checkbox(&mut mv, "Move to…").changed() {
            it.to = mv.then_some([(it.at[0] + 0.3).min(1.0), it.at[1]]);
        }
        if let Some(to) = &mut it.to {
            ui.add(egui::Slider::new(&mut to[0], -0.2..=1.2).text("x"));
            ui.add(egui::Slider::new(&mut to[1], -0.2..=1.2).text("y"));
        }
    } else {
        label(ui, "START POINT");
        ui.add(egui::Slider::new(&mut it.at[0], 0.0..=1.0).text("x"));
        ui.add(egui::Slider::new(&mut it.at[1], 0.0..=1.0).text("y"));
    }
    {
        label(ui, "COLOR");
        color_hex(ui, &mut it.color);
    }
    label(ui, "ANIMATION");
    pick(ui, &mut it.anim, &[("none", "None"), ("pop_in", "Pop in"), ("fade_in", "Fade in"), ("slide_in", "Slide in"), ("bounce", "Bounce"), ("wobble", "Wobble"), ("walk", "Walk"), ("typewriter", "Typewriter")]);
    ui.add(egui::Slider::new(&mut it.dur, 0.05..=5.0).text("anim secs"));
    label(ui, "TIMING (s)");
    ui.add(egui::Slider::new(&mut it.start, 0.0..=scene_dur).text("start"));
    let mut has_end = it.end.is_some();
    if ui.checkbox(&mut has_end, "Ends before scene does / movement end").changed() {
        it.end = has_end.then_some(scene_dur);
    }
    if let Some(e) = &mut it.end {
        ui.add(egui::Slider::new(e, (it.start + 0.05)..=scene_dur.max(it.start + 0.06)).text("end"));
    }
    ui.add_space(10.0);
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
        if ui.button("Delete").clicked() {
            *act = 4;
        }
    });
}
