//! Editor state, history, playback and the top-level layout.
use crate::theme::*;
use directr::scene::{render, view, Item, Project, Scene, Video};
use eframe::egui::{self, Color32, RichText, TextureHandle, TextureOptions};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sel {
    None,
    Scene(usize),
    Item(usize, usize),
    Audio(usize),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Media,
    Text,
    Sprites,
    Shapes,
    Effects,
    Script,
}

pub struct Studio {
    pub proj: Project,
    pub saved: Project,
    pub path: Option<PathBuf>,
    pub undo: Vec<Project>,
    pub redo: Vec<Project>,
    in_drag: bool,
    skip_hist: bool,
    pub t: f32,
    pub playing: bool,
    pub looping: bool,
    pub sel: Sel,
    pub tab: Tab,
    pub version: u64,
    tex: Option<TextureHandle>,
    tex_key: (u64, u32, usize),
    pub px_per_s: f32,
    pub scroll_x: f32,
    pub drag_orig: (f32, f32),
    pub thumbs: Vec<Option<TextureHandle>>,
    pub thumb_ver: u64,
    pub snap: bool,
    pub script: String,
    pub script_mood: usize,
    pub script_speed: usize,
    pub script_vertical: bool,
    pub export: crate::export_ui::ExportUi,
    pub player: crate::player::Player,
    pub toast: Option<(String, Instant)>,
    pub confirm_close: bool,
    allow_close: bool,
    pub shot: Option<String>,
    frames: u32,
    title: String,
}

pub fn new_project() -> Project {
    let mut sc = Scene::default();
    sc.item.push(Item {
        kind: "text".into(),
        text: "HELLO".into(),
        at: [0.5, 0.45],
        size: 10.0,
        anim: "pop_in".into(),
        ..Item::default()
    });
    Project { video: Video::default(), audio: vec![], scenes: vec![sc] }
}

pub fn fmt_time(t: f32) -> String {
    let t = t.max(0.0);
    format!("{:02}:{:02}.{:02}", (t / 60.0) as u32, (t % 60.0) as u32, ((t % 1.0) * 100.0) as u32)
}

impl Studio {
    pub fn new(path: Option<String>, shot: Option<String>) -> Self {
        let mut proj = new_project();
        let mut p = None;
        if let Some(pa) = path {
            match std::fs::read_to_string(&pa).map_err(|e| e.to_string()).and_then(|s| toml::from_str::<Project>(&s).map_err(|e| e.to_string())) {
                Ok(loaded) if !loaded.scenes.is_empty() => {
                    proj = loaded;
                    p = Some(PathBuf::from(pa));
                }
                Ok(_) => eprintln!("{pa}: no scenes"),
                Err(e) => eprintln!("{pa}: {e}"),
            }
        }
        Studio {
            saved: proj.clone(),
            proj,
            path: p,
            undo: vec![],
            redo: vec![],
            in_drag: false,
            skip_hist: false,
            t: 0.0,
            playing: false,
            looping: false,
            sel: Sel::None,
            tab: Tab::Text,
            version: 0,
            tex: None,
            tex_key: (u64::MAX, 0, 0),
            px_per_s: 90.0,
            scroll_x: 0.0,
            drag_orig: (0.0, 0.0),
            thumbs: vec![],
            thumb_ver: u64::MAX,
            snap: true,
            script: String::new(),
            script_mood: 1,
            script_speed: 1,
            script_vertical: false,
            export: Default::default(),
            player: crate::player::Player::new(),
            toast: None,
            confirm_close: false,
            allow_close: false,
            shot,
            frames: 0,
            title: String::new(),
        }
    }

    pub fn total(&self) -> f32 {
        self.proj.duration()
    }

    pub fn dirty(&self) -> bool {
        self.proj != self.saved
    }

    pub fn say(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    // ---------- history ----------
    fn track_history(&mut self, before: Project, ctx: &egui::Context) {
        let down = ctx.input(|i| i.pointer.any_down());
        if self.skip_hist {
            self.skip_hist = false;
        } else if self.proj != before {
            self.version += 1;
            // one undo step per drag, not per frame
            if !(self.in_drag && down) {
                self.undo.push(before);
                if self.undo.len() > 200 {
                    self.undo.remove(0);
                }
                self.redo.clear();
            }
            self.in_drag = down;
        }
        if !down {
            self.in_drag = false;
        }
    }

    pub fn do_undo(&mut self) {
        if let Some(p) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.proj, p));
            self.after_jump();
        }
    }

    pub fn do_redo(&mut self) {
        if let Some(p) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.proj, p));
            self.after_jump();
        }
    }

    fn after_jump(&mut self) {
        self.version += 1;
        self.in_drag = false;
        self.skip_hist = true;
        self.t = self.t.min(self.total());
        self.sel = Sel::None;
    }

    pub fn load(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|s| toml::from_str::<Project>(&s).map_err(|e| e.to_string())) {
            Ok(p) if !p.scenes.is_empty() => {
                self.proj = p;
                self.saved = self.proj.clone();
                self.undo.clear();
                self.redo.clear();
                self.path = Some(path);
                self.t = 0.0;
                self.after_jump();
            }
            Ok(_) => self.say("That project has no scenes"),
            Err(e) => self.say(format!("Could not open: {e}")),
        }
    }

    pub fn save(&mut self, as_new: bool) {
        let path = match (&self.path, as_new) {
            (Some(p), false) => p.clone(),
            _ => match rfd::FileDialog::new().add_filter("Directr project", &["toml"]).set_file_name("project.toml").save_file() {
                Some(p) => p,
                None => return,
            },
        };
        match toml::to_string_pretty(&self.proj).map_err(|e| e.to_string()).and_then(|s| std::fs::write(&path, s).map_err(|e| e.to_string())) {
            Ok(()) => {
                self.saved = self.proj.clone();
                self.path = Some(path);
                self.say("Saved");
            }
            Err(e) => self.say(format!("Save failed: {e}")),
        }
    }

    pub fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Directr project", &["toml"]).pick_file() {
            self.load(p);
        }
    }

    pub fn new_doc(&mut self) {
        self.proj = new_project();
        self.saved = self.proj.clone();
        self.undo.clear();
        self.redo.clear();
        self.path = None;
        self.t = 0.0;
        self.after_jump();
    }

    // ---------- editing helpers ----------
    pub fn cur_scene(&self) -> usize {
        view(&self.proj, self.t).idx
    }

    /// Add an item to the scene under the playhead, starting at the playhead.
    pub fn add_item(&mut self, mut it: Item) {
        let v = view(&self.proj, self.t);
        let dur = self.proj.scenes[v.idx].duration;
        it.start = v.st.min((dur - 0.5).max(0.0));
        let sc = &mut self.proj.scenes[v.idx];
        sc.item.push(it);
        self.sel = Sel::Item(v.idx, sc.item.len() - 1);
    }

    pub fn add_scene(&mut self, sc: Scene) {
        let at = match self.sel {
            Sel::Scene(i) | Sel::Item(i, _) => i + 1,
            _ => self.proj.scenes.len(),
        };
        self.proj.scenes.insert(at, sc);
        self.sel = Sel::Scene(at);
    }

    pub fn delete_selected(&mut self) {
        match self.sel {
            Sel::Scene(i) if self.proj.scenes.len() > 1 => {
                self.proj.scenes.remove(i);
            }
            Sel::Item(i, j) => {
                self.proj.scenes[i].item.remove(j);
            }
            Sel::Audio(k) => {
                self.proj.audio.remove(k);
            }
            _ => return,
        }
        self.sel = Sel::None;
        self.t = self.t.min(self.total());
    }

    pub fn duplicate_selected(&mut self) {
        match self.sel {
            Sel::Scene(i) => {
                let c = self.proj.scenes[i].clone();
                self.proj.scenes.insert(i + 1, c);
                self.sel = Sel::Scene(i + 1);
            }
            Sel::Item(i, j) => {
                let mut c = self.proj.scenes[i].item[j].clone();
                c.at[0] = (c.at[0] + 0.04).min(1.0);
                c.at[1] = (c.at[1] + 0.04).min(1.0);
                self.proj.scenes[i].item.push(c);
                self.sel = Sel::Item(i, self.proj.scenes[i].item.len() - 1);
            }
            _ => {}
        }
    }

    /// Cut the scene under the playhead in two, splitting items that span the cut.
    pub fn split_at_playhead(&mut self) {
        let v = view(&self.proj, self.t);
        let dur = self.proj.scenes[v.idx].duration;
        let cut = v.st;
        if cut < 0.1 || dur - cut < 0.1 {
            self.say("Move the playhead inside a scene to split it");
            return;
        }
        let mut a = self.proj.scenes[v.idx].clone();
        let mut b = a.clone();
        a.duration = cut;
        a.item.retain(|it| it.start < cut);
        for it in &mut a.item {
            if let Some(e) = it.end {
                it.end = Some(e.min(cut));
            }
        }
        b.duration = dur - cut;
        b.transition = "cut".into();
        b.item.retain(|it| it.end.is_none_or(|e| e > cut));
        for it in &mut b.item {
            it.start = (it.start - cut).max(0.0);
            if let Some(e) = it.end {
                it.end = Some(e - cut);
            }
        }
        self.proj.scenes[v.idx] = a;
        self.proj.scenes.insert(v.idx + 1, b);
        self.sel = Sel::Scene(v.idx + 1);
    }

    // ---------- playback ----------
    pub fn toggle_play(&mut self) {
        if self.playing {
            self.playing = false;
            self.player.stop();
        } else {
            if self.t >= self.total() - 0.01 {
                self.t = 0.0;
            }
            self.playing = true;
            self.player.play(&self.proj, self.t);
        }
    }

    pub fn seek(&mut self, t: f32) {
        self.t = t.clamp(0.0, self.total());
        if self.playing {
            self.player.play(&self.proj, self.t);
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if !self.playing {
            return;
        }
        self.t += ctx.input(|i| i.stable_dt).min(0.1);
        if self.t >= self.total() {
            if self.looping {
                self.t = 0.0;
                self.player.play(&self.proj, 0.0);
            } else {
                self.t = self.total();
                self.playing = false;
                self.player.stop();
            }
        }
        ctx.request_repaint();
    }

    /// Re-render the preview texture only when the project or time changed.
    pub fn preview_texture(&mut self, ctx: &egui::Context) -> egui::TextureId {
        let (vw, vh) = (self.proj.video.width.max(1), self.proj.video.height.max(1));
        let pw = vw.min(960);
        let key = (self.version, self.t.to_bits(), pw);
        if self.tex.is_none() || key != self.tex_key {
            let mut pp = self.proj.clone();
            pp.video.width = pw;
            pp.video.height = ((pw * vh) as f32 / vw as f32).round().max(1.0) as usize;
            let cv = render(&pp, self.t);
            let img = egui::ColorImage::from_rgb([cv.w, cv.h], &cv.rgb());
            match &mut self.tex {
                Some(t) => t.set(img, TextureOptions::LINEAR),
                None => self.tex = Some(ctx.load_texture("preview", img, TextureOptions::LINEAR)),
            }
            self.tex_key = key;
        }
        self.tex.as_ref().unwrap().id()
    }

    // ---------- shortcuts ----------
    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let typing = ctx.egui_wants_keyboard_input();
        let cmd = |ctx: &egui::Context, k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, k));
        let cmd_shift = |ctx: &egui::Context, k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, k));
        if cmd_shift(ctx, Key::Z) || cmd(ctx, Key::Y) {
            self.do_redo();
        } else if cmd(ctx, Key::Z) {
            self.do_undo();
        }
        if cmd(ctx, Key::S) {
            self.save(false);
        }
        if cmd(ctx, Key::O) {
            self.open_dialog();
        }
        if cmd(ctx, Key::E) {
            self.export.open = true;
        }
        if cmd(ctx, Key::D) {
            self.duplicate_selected();
        }
        if typing {
            return;
        }
        let key = |ctx: &egui::Context, k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if key(ctx, Key::Space) {
            self.toggle_play();
        }
        if key(ctx, Key::Delete) || key(ctx, Key::Backspace) {
            self.delete_selected();
        }
        if key(ctx, Key::S) {
            self.split_at_playhead();
        }
        let step = 1.0 / self.proj.video.fps.max(1) as f32;
        if key(ctx, Key::ArrowLeft) {
            self.seek(self.t - step);
        }
        if key(ctx, Key::ArrowRight) {
            self.seek(self.t + step);
        }
        if key(ctx, Key::Home) {
            self.seek(0.0);
        }
        if key(ctx, Key::End) {
            self.seek(self.total());
        }
    }

    // ---------- top bar ----------
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top").exact_size(44.0).frame(egui::Frame::new().fill(BG0).inner_margin(egui::Margin::symmetric(12, 6))).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new("◆ Directr").strong().size(17.0).color(ACCENT));
                ui.add_space(10.0);
                ui.menu_button("File", |ui| {
                    if ui.button("New project").clicked() {
                        self.new_doc();
                        ui.close();
                    }
                    if ui.button("Open…   Ctrl+O").clicked() {
                        self.open_dialog();
                        ui.close();
                    }
                    if ui.button("Save   Ctrl+S").clicked() {
                        self.save(false);
                        ui.close();
                    }
                    if ui.button("Save as…").clicked() {
                        self.save(true);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Export…   Ctrl+E").clicked() {
                        self.export.open = true;
                        ui.close();
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("Undo   Ctrl+Z")).clicked() {
                        self.do_undo();
                        ui.close();
                    }
                    if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("Redo   Ctrl+Shift+Z")).clicked() {
                        self.do_redo();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Split at playhead   S").clicked() {
                        self.split_at_playhead();
                        ui.close();
                    }
                    if ui.button("Duplicate   Ctrl+D").clicked() {
                        self.duplicate_selected();
                        ui.close();
                    }
                    if ui.button("Delete   Del").clicked() {
                        self.delete_selected();
                        ui.close();
                    }
                });
                let name = self.path.as_ref().and_then(|p| p.file_stem()).map_or("Untitled".to_string(), |s| s.to_string_lossy().into());
                let title = format!("{name}{}", if self.dirty() { " •" } else { "" });
                ui.add_space(ui.available_width() / 2.0 - 70.0);
                ui.label(RichText::new(&title).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = egui::Button::new(RichText::new("Export").strong().color(Color32::BLACK)).fill(ACCENT).min_size(egui::vec2(90.0, 28.0));
                    if ui.add(b).clicked() {
                        self.export.open = true;
                    }
                    if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("↷")).on_hover_text("Redo").clicked() {
                        self.do_redo();
                    }
                    if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("↶")).on_hover_text("Undo").clicked() {
                        self.do_undo();
                    }
                });
                if self.title != title {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(format!("{title} — Directr Studio")));
                    self.title = title;
                }
            });
        });
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        if let Some((msg, at)) = &self.toast {
            if at.elapsed().as_secs_f32() > 3.0 {
                self.toast = None;
                return;
            }
            egui::Area::new(egui::Id::unique("toast")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -250.0]).order(egui::Order::Foreground).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).fill(BG2).show(ui, |ui| ui.label(msg));
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    fn close_guard(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty() && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_close = true;
        }
        if self.confirm_close {
            egui::Window::new("Unsaved changes").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label("Close without saving your project?");
                ui.horizontal(|ui| {
                    if ui.button("Save and close").clicked() {
                        self.save(false);
                        if !self.dirty() {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        self.confirm_close = false;
                    }
                    if ui.button("Discard").clicked() {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm_close = false;
                    }
                });
            });
        }
    }

    /// Hidden `--screenshot file.png` mode used for visual checks.
    fn screenshot_mode(&mut self, ctx: &egui::Context) {
        let Some(path) = self.shot.clone() else { return };
        self.frames += 1;
        ctx.request_repaint();
        if self.frames == 10 {
            ctx.request_screenshot(move |img| {
                let rgba: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                let f = std::fs::File::create(&path).unwrap();
                let mut enc = png::Encoder::new(std::io::BufWriter::new(f), img.width() as u32, img.height() as u32);
                enc.set_color(png::ColorType::Rgba);
                enc.set_depth(png::BitDepth::Eight);
                enc.write_header().unwrap().write_image_data(&rgba).unwrap();
                std::process::exit(0);
            });
        }
    }
}

impl eframe::App for Studio {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let before = self.proj.clone();
        self.tick(&ctx);
        self.shortcuts(&ctx);
        self.top_bar(ui);
        self.timeline_panel(ui);
        self.library_panel(ui);
        self.inspector_panel(ui);
        self.preview_panel(ui);
        self.export_window(&ctx);
        self.toasts(&ctx);
        self.close_guard(&ctx);
        self.screenshot_mode(&ctx);
        self.track_history(before, &ctx);
    }
}
