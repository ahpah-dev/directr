//! Editor state, history, playback, workspace modes and Dinoctor-style top bar.
use crate::icons::{self, VecIcon};
use crate::theme::*;
use directr::connect::{self, AgentKind};
use directr::ipc::LiveBridge;
use directr::scene::{render, view, Item, Project, Scene};
use directr::styles::{build_template, style_by_id, ART_STYLES, TEMPLATES};
use eframe::egui::{self, Pos2, RichText, Stroke, TextureHandle, TextureOptions};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sel {
    None,
    Scene(usize),
    Item(usize, usize),
    Audio(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    SoundAndScript,
    Scene,
    Thumbnail,
    Storyboard,
    Learn,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LeftView {
    // Rail tabs
    Style,
    Media,
    Samples,
    Background,
    People,
    Objects,
    // Action strip tool tabs
    Effects,
    Camera,
    Light,
    Path,
    Action,
    Voice,
    Text,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PropTarget {
    Layer,
    Camera,
    Background,
    World,
    Light,
    Shot,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LayerTab {
    Place,
    Color,
    Moves,
    Rig,
    Blend,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TimelineView {
    Shots,
    Keyframes,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TrackDensity {
    Big,
    Small,
    Bars,
}

#[derive(Clone)]
pub struct MediaAsset {
    pub path: PathBuf,
    pub name: String,
    pub folder: String,
    pub is_audio: bool,
}

pub struct Studio {
    pub proj: Project,
    pub saved: Project,
    last_proj: Project,
    pub path: Option<PathBuf>,
    pub undo: Vec<Project>,
    pub redo: Vec<Project>,
    in_drag: bool,
    skip_hist: bool,
    pub t: f32,
    pub playing: bool,
    pub looping: bool,
    pub muted: bool,
    pub move_on_screen: bool,
    pub show_grid: bool,
    pub quality_full: bool,
    pub sel: Sel,
    pub sel_scenes: BTreeSet<usize>,
    pub sel_items: BTreeSet<(usize, usize)>,
    pub sel_audio: BTreeSet<usize>,
    pub marquee_start: Option<Pos2>,
    pub marquee_base_scenes: BTreeSet<usize>,
    pub marquee_base_items: BTreeSet<(usize, usize)>,
    pub marquee_base_audio: BTreeSet<usize>,
    pub multi_item_orig: Vec<(usize, usize, f32, Option<f32>)>,
    pub multi_audio_orig: Vec<(usize, f32)>,
    pub mode: Mode,
    pub left_view: LeftView,
    pub prop_target: PropTarget,
    pub layer_tab: LayerTab,
    pub tl_view: TimelineView,
    pub tl_density: TrackDensity,
    pub version: u64,
    tex: Option<TextureHandle>,
    tex_key: (u64, u32, usize),
    pub px_per_s: f32,
    pub scroll_x: f32,
    pub drag_orig: (f32, f32),
    pub thumbs: Vec<Option<TextureHandle>>,
    pub thumb_ver: u64,
    pub thumb_cursor: usize,
    pub media_bins: Vec<String>,
    pub active_bin: String,
    pub media_assets: Vec<MediaAsset>,
    pub media_thumbs: std::collections::HashMap<String, TextureHandle>,
    pub templates_open: bool,
    pub sfx_picker_open: bool,
    pub ai_connect_open: bool,
    pub customizer: crate::customizer::CustomizerState,
    pub tts: crate::tts_ui::TtsState,
    pub show_rig_gizmos: bool,
    pub pen_draw_mode: bool,
    pub mask_edit_mode: bool,
    pub mic: Option<crate::recorder::MicRecorder>,
    pub live_bridge: LiveBridge,
    bridge_wake_set: bool,
    pub learn_tab: usize,
    pub learn_feeling: usize,
    pub snap: bool,
    pub rec_arm: bool,
    pub rec_play: bool,
    pub script: String,
    pub script_mood: usize,
    pub script_speed: usize,
    pub script_vertical: bool,
    pub thumb_title: String,
    pub thumb_sel: usize,
    pub thumb_safe_zone: bool,
    pub thumb_tex: Option<TextureHandle>,
    pub thumb_tex_key: (u64, usize),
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
    build_template("casinoman")
}

pub fn fmt_time(t: f32) -> String {
    let t = t.max(0.0);
    format!("{}:{:04.1}", (t / 60.0) as u32, t % 60.0)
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
        let live_bridge = LiveBridge::start(proj.clone(), 0.85);
        Studio {
            saved: proj.clone(),
            last_proj: proj.clone(),
            proj,
            path: p,
            undo: vec![],
            redo: vec![],
            in_drag: false,
            skip_hist: false,
            t: 0.85,
            playing: false,
            looping: false,
            muted: false,
            move_on_screen: true,
            show_grid: false,
            quality_full: true,
            sel: Sel::Item(0, 0),
            sel_scenes: BTreeSet::new(),
            sel_items: [(0, 0)].into_iter().collect(),
            sel_audio: BTreeSet::new(),
            marquee_start: None,
            marquee_base_scenes: BTreeSet::new(),
            marquee_base_items: BTreeSet::new(),
            marquee_base_audio: BTreeSet::new(),
            multi_item_orig: vec![],
            multi_audio_orig: vec![],
            mode: Mode::Scene,
            left_view: LeftView::Media,
            prop_target: PropTarget::Layer,
            layer_tab: LayerTab::Place,
            tl_view: TimelineView::Shots,
            tl_density: TrackDensity::Big,
            version: 0,
            tex: None,
            tex_key: (u64::MAX, 0, 0),
            px_per_s: 88.0,
            scroll_x: 0.0,
            drag_orig: (0.0, 0.0),
            thumbs: vec![],
            thumb_ver: u64::MAX,
            thumb_cursor: 0,
            media_bins: vec!["Intro".into()],
            active_bin: "Intro".into(),
            media_assets: vec![],
            media_thumbs: Default::default(),
            templates_open: false,
            sfx_picker_open: false,
            ai_connect_open: false,
            customizer: Default::default(),
            tts: Default::default(),
            show_rig_gizmos: true,
            pen_draw_mode: false,
            mask_edit_mode: false,
            mic: None,
            live_bridge,
            bridge_wake_set: false,
            learn_tab: 0,
            learn_feeling: 0,
            snap: true,
            rec_arm: false,
            rec_play: true,
            script: "In 2007, a man from Ohio started visiting a quiet river town.\nHe wasn't a tourist. He was a finance executive with a secret.\nEvery Friday night, the stakes climbed higher.".into(),
            script_mood: 0,
            script_speed: 1,
            script_vertical: false,
            thumb_title: "Why Nobody Noticed For 4 Years".into(),
            thumb_sel: 0,
            thumb_safe_zone: true,
            thumb_tex: None,
            thumb_tex_key: (u64::MAX, 0),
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
        self.proj.duration().max(0.1)
    }

    pub fn dirty(&self) -> bool {
        self.proj != self.saved
    }

    pub fn say(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    // ---------- history ----------
    fn track_history(&mut self, ctx: &egui::Context) {
        let down = ctx.input(|i| i.pointer.any_down());
        if self.skip_hist {
            self.skip_hist = false;
            self.last_proj = self.proj.clone();
        } else if self.proj != self.last_proj {
            self.version += 1;
            let before = std::mem::replace(&mut self.last_proj, self.proj.clone());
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
        self.select_single(Sel::Scene(self.cur_scene()));
    }

    pub fn select_single(&mut self, s: Sel) {
        self.sel = s;
        self.sel_scenes.clear();
        self.sel_items.clear();
        self.sel_audio.clear();
        match s {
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

    pub fn multi_count(&self) -> usize {
        self.sel_scenes.len() + self.sel_items.len() + self.sel_audio.len()
    }

    pub fn is_scene_selected(&self, i: usize) -> bool {
        self.sel_scenes.contains(&i) || matches!(self.sel, Sel::Scene(s) | Sel::Item(s, _) if s == i)
    }

    pub fn is_item_selected(&self, i: usize, j: usize) -> bool {
        self.sel_items.contains(&(i, j)) || self.sel == Sel::Item(i, j)
    }

    pub fn is_audio_selected(&self, k: usize) -> bool {
        self.sel_audio.contains(&k) || self.sel == Sel::Audio(k)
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

    pub fn load_template(&mut self, id: &str) {
        self.proj = build_template(id);
        self.undo.clear();
        self.redo.clear();
        self.path = None;
        self.t = 0.4;
        self.version += 1;
        self.sel = if !self.proj.scenes[0].item.is_empty() { Sel::Item(0, 0) } else { Sel::Scene(0) };
        self.mode = Mode::Scene;
        self.templates_open = false;
        self.say("Loaded template");
    }

    pub fn apply_world_style(&mut self, style_id: &str) {
        let st = style_by_id(style_id);
        self.proj.video.style = st.id.into();
        let lp = directr::styles::light_preset(st.default_light);
        for sc in &mut self.proj.scenes {
            sc.bg = Some(directr::scene::Bg::Two([st.bg_top.into(), st.bg_bot.into()]));
            sc.ground = st.ground;
            sc.ground_color = st.ground_col.into();
            sc.light = lp.id.into();
            sc.light_pos = lp.pos;
            sc.light_color = lp.color.into();
            sc.light_intensity = lp.intensity;
            sc.light_ambient = lp.ambient;
            sc.light_radius = lp.radius;
            sc.light_pattern = lp.pattern.into();
        }
        self.say(format!("World style: {}", st.name));
    }

    // ---------- editing helpers ----------
    pub fn cur_scene(&self) -> usize {
        view(&self.proj, self.t).idx
    }

    pub fn scene_start_time(&self, idx: usize) -> f32 {
        self.proj.scenes.iter().take(idx).map(|s| s.duration).sum()
    }

    pub fn jump_prev_shot(&mut self) {
        let i = self.cur_scene();
        let st = self.scene_start_time(i);
        if self.t - st > 0.15 || i == 0 {
            self.seek(st);
        } else {
            self.seek(self.scene_start_time(i - 1));
        }
    }

    pub fn jump_next_shot(&mut self) {
        let i = self.cur_scene();
        if i + 1 < self.proj.scenes.len() {
            self.seek(self.scene_start_time(i + 1));
        } else {
            self.seek(self.total());
        }
    }

    pub fn add_item(&mut self, mut it: Item) {
        let v = view(&self.proj, self.t);
        let dur = self.proj.scenes[v.idx].duration;
        it.start = v.st.min((dur - 0.5).max(0.0));
        let sc = &mut self.proj.scenes[v.idx];
        sc.item.push(it);
        self.sel = Sel::Item(v.idx, sc.item.len() - 1);
        self.prop_target = PropTarget::Layer;
    }

    pub fn add_scene(&mut self, mut sc: Scene) {
        let st = style_by_id(&self.proj.video.style);
        if sc.bg.is_none() {
            sc.bg = Some(directr::scene::Bg::Two([st.bg_top.into(), st.bg_bot.into()]));
            sc.ground = st.ground;
            sc.ground_color = st.ground_col.into();
        }
        let at = match self.sel {
            Sel::Scene(i) | Sel::Item(i, _) => i + 1,
            _ => self.proj.scenes.len(),
        };
        let t_new = self.scene_start_time(at.min(self.proj.scenes.len()));
        self.proj.scenes.insert(at, sc);
        self.sel = Sel::Scene(at);
        self.seek(t_new);
    }

    pub fn delete_selected(&mut self) {
        if self.multi_count() > 1 {
            // Delete items in reverse order per scene
            let mut items: Vec<(usize, usize)> = self.sel_items.iter().copied().collect();
            items.sort_by(|a, b| b.cmp(a));
            for (i, j) in items {
                if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                    self.proj.scenes[i].item.remove(j);
                }
            }
            let mut audios: Vec<usize> = self.sel_audio.iter().copied().collect();
            audios.sort_by(|a, b| b.cmp(a));
            for k in audios {
                if k < self.proj.audio.len() {
                    self.proj.audio.remove(k);
                }
            }
            let mut scenes: Vec<usize> = self.sel_scenes.iter().copied().collect();
            scenes.sort_by(|a, b| b.cmp(a));
            for i in scenes {
                if self.proj.scenes.len() > 1 && i < self.proj.scenes.len() {
                    self.proj.scenes.remove(i);
                }
            }
            self.t = self.t.min(self.total());
            self.select_single(Sel::Scene(self.cur_scene().min(self.proj.scenes.len().saturating_sub(1))));
            return;
        }

        match self.sel {
            Sel::Scene(i) if self.proj.scenes.len() > 1 => {
                self.proj.scenes.remove(i);
            }
            Sel::Item(i, j) if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() => {
                self.proj.scenes[i].item.remove(j);
            }
            Sel::Audio(k) if k < self.proj.audio.len() => {
                self.proj.audio.remove(k);
            }
            _ => return,
        }
        self.t = self.t.min(self.total());
        self.select_single(Sel::Scene(self.cur_scene().min(self.proj.scenes.len().saturating_sub(1))));
    }

    pub fn duplicate_selected(&mut self) {
        if self.multi_count() > 1 {
            let mut new_items = BTreeSet::new();
            let items: Vec<(usize, usize)> = self.sel_items.iter().copied().collect();
            for (i, j) in items {
                if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                    let mut c = self.proj.scenes[i].item[j].clone();
                    c.at[0] = (c.at[0] + 0.04).min(1.0);
                    c.at[1] = (c.at[1] + 0.04).min(1.0);
                    self.proj.scenes[i].item.push(c);
                    new_items.insert((i, self.proj.scenes[i].item.len() - 1));
                }
            }
            let mut new_audio = BTreeSet::new();
            let audios: Vec<usize> = self.sel_audio.iter().copied().collect();
            for k in audios {
                if k < self.proj.audio.len() {
                    let mut c = self.proj.audio[k].clone();
                    c.start += 0.25;
                    self.proj.audio.push(c);
                    new_audio.insert(self.proj.audio.len() - 1);
                }
            }
            self.sel_items = new_items;
            self.sel_audio = new_audio;
            self.sel_scenes.clear();
            self.sel = self
                .sel_items
                .iter()
                .next()
                .map(|&(i, j)| Sel::Item(i, j))
                .or_else(|| self.sel_audio.iter().next().map(|&k| Sel::Audio(k)))
                .unwrap_or(Sel::None);
            return;
        }

        match self.sel {
            Sel::Scene(i) => {
                let c = self.proj.scenes[i].clone();
                self.proj.scenes.insert(i + 1, c);
                self.select_single(Sel::Scene(i + 1));
            }
            Sel::Item(i, j) => {
                let mut c = self.proj.scenes[i].item[j].clone();
                c.at[0] = (c.at[0] + 0.04).min(1.0);
                c.at[1] = (c.at[1] + 0.04).min(1.0);
                self.proj.scenes[i].item.push(c);
                let nj = self.proj.scenes[i].item.len() - 1;
                self.select_single(Sel::Item(i, nj));
            }
            Sel::Audio(k) if k < self.proj.audio.len() => {
                let mut c = self.proj.audio[k].clone();
                c.start += 0.25;
                self.proj.audio.push(c);
                self.select_single(Sel::Audio(self.proj.audio.len() - 1));
            }
            _ => {}
        }
    }

    pub fn split_at_playhead(&mut self) {
        let v = view(&self.proj, self.t);
        let dur = self.proj.scenes[v.idx].duration;
        let cut = v.st;
        if cut < 0.1 || dur - cut < 0.1 {
            self.say("Move the playhead inside a shot to split it");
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

    /// Auto-place studio SFX on scene transitions, camera moves, rig actions, and layer entrances.
    pub fn auto_sfx(&mut self) {
        self.proj.audio.retain(|a| a.lane != "sfx" || a.label.starts_with("Manual:"));
        let mut off = 0.0f32;
        let mut added = 0;
        for (i, sc) in self.proj.scenes.iter().enumerate() {
            if i > 0 {
                let sfx_id = match sc.transition.as_str() {
                    "crossfade" => "soft_whoosh",
                    "wipe_left" => "curtain_sweep",
                    "zoom_in" => "zoom_swoosh",
                    _ => "click",
                };
                self.proj.audio.push(directr::scene::Audio {
                    lane: "sfx".into(),
                    sfx: sfx_id.into(),
                    label: format!("Shot {} {}", i + 1, sfx_id),
                    start: (off - 0.15).max(0.0),
                    volume: 0.65,
                    ..Default::default()
                });
                added += 1;
            }
            match sc.camera.as_str() {
                "crash_zoom" | "dolly_zoom" => {
                    self.proj.audio.push(directr::scene::Audio {
                        lane: "sfx".into(),
                        sfx: "sub_drop".into(),
                        label: "Camera Impact".into(),
                        start: off,
                        volume: 0.72,
                        ..Default::default()
                    });
                    added += 1;
                }
                "whip_pan" => {
                    self.proj.audio.push(directr::scene::Audio {
                        lane: "sfx".into(),
                        sfx: "whip".into(),
                        label: "Whip Pan".into(),
                        start: off,
                        volume: 0.70,
                        ..Default::default()
                    });
                    added += 1;
                }
                _ => {}
            }
            for it in &sc.item {
                if it.anim != "none" {
                    let sfx_id = if it.frame_style == "polaroid" {
                        "shutter"
                    } else if it.anim == "typewriter" {
                        "type_key"
                    } else if it.anim == "slide_in" {
                        "card_slide"
                    } else if it.kind == "pie_chart" || it.kind == "bar_chart" {
                        "chime"
                    } else {
                        "pop"
                    };
                    self.proj.audio.push(directr::scene::Audio {
                        lane: "sfx".into(),
                        sfx: sfx_id.into(),
                        label: format!("{} {}", it.display_name(0), sfx_id),
                        start: off + it.start,
                        volume: 0.58,
                        ..Default::default()
                    });
                    added += 1;
                }
                if it.action == "jump" {
                    self.proj.audio.push(directr::scene::Audio {
                        lane: "sfx".into(),
                        sfx: "jump_boing".into(),
                        label: "Rig Jump".into(),
                        start: off + 0.1,
                        volume: 0.50,
                        ..Default::default()
                    });
                    added += 1;
                }
            }
            off += sc.duration;
        }
        self.say(format!("Auto-SFX placed {added} studio cues"));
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
            if !self.muted {
                self.player.play(&self.proj, self.t);
            }
        }
    }

    pub fn seek(&mut self, t: f32) {
        self.t = t.clamp(0.0, self.total());
        if self.playing && !self.muted {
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
                if !self.muted {
                    self.player.play(&self.proj, 0.0);
                }
            } else {
                self.t = self.total();
                self.playing = false;
                self.player.stop();
            }
        }
        ctx.request_repaint();
    }

    pub fn preview_texture(&mut self, ctx: &egui::Context) -> egui::TextureId {
        let (vw, vh) = (self.proj.video.width.max(1), self.proj.video.height.max(1));
        let interactive = self.playing || ctx.input(|i| i.pointer.any_down());
        let max_w = if interactive {
            480
        } else if self.quality_full {
            900
        } else {
            640
        };
        let pw = vw.min(max_w);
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
        if cmd(ctx, Key::A) && self.mode == Mode::Scene {
            self.sel_scenes.clear();
            self.sel_items.clear();
            self.sel_audio.clear();
            for (i, sc) in self.proj.scenes.iter().enumerate() {
                for j in 0..sc.item.len() {
                    self.sel_items.insert((i, j));
                }
            }
            for k in 0..self.proj.audio.len() {
                self.sel_audio.insert(k);
            }
            self.sel = self
                .sel_items
                .iter()
                .next()
                .map(|&(i, j)| Sel::Item(i, j))
                .or_else(|| self.sel_audio.iter().next().map(|&k| Sel::Audio(k)))
                .unwrap_or(Sel::None);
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

    // ---------- Dinoctor-style Top Bar ----------
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top")
            .exact_size(50.0)
            .frame(egui::Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    if draw_dino_badge(ui, 30.0).on_hover_text("Directr Studio (Dinoctor workflow)").clicked() {
                        self.mode = Mode::Scene;
                    }
                    let name = self.path.as_ref().and_then(|p| p.file_stem()).map_or("Casinoman".to_string(), |s| s.to_string_lossy().into());
                    let title = format!("{name}{}", if self.dirty() { " •" } else { "" });
                    ui.menu_button(RichText::new(&title).strong().size(13.5).color(TEXT), |ui| {
                        if ui.button("New project from template…").clicked() {
                            self.templates_open = true;
                            ui.close();
                        }
                        if ui.button("New blank shot").clicked() {
                            self.proj = Project { video: Default::default(), scenes: vec![Scene::default()], audio: vec![], thumbnail: None };
                            self.path = None;
                            self.t = 0.0;
                            self.after_jump();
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
                        if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("Undo   Ctrl+Z")).clicked() {
                            self.do_undo();
                            ui.close();
                        }
                        if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("Redo   Ctrl+Shift+Z")).clicked() {
                            self.do_redo();
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Export…   Ctrl+E").clicked() {
                            self.export.open = true;
                            ui.close();
                        }
                    });
                    for (icon_v, enabled, tip, is_undo) in [
                        (VecIcon::Undo, !self.undo.is_empty(), "Undo (Ctrl+Z)", true),
                        (VecIcon::Redo, !self.redo.is_empty(), "Redo (Ctrl+Shift+Z)", false),
                    ] {
                        let (r, resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                        if resp.hovered() && enabled {
                            ui.painter().rect_filled(r, 5.0, BG3);
                        }
                        let col = if !enabled { MUTED2 } else if resp.hovered() { TEXT } else { MUTED };
                        icons::paint(ui.painter(), r.center(), 13.0, icon_v, col);
                        if resp.on_hover_text(tip).clicked() && enabled {
                            if is_undo { self.do_undo(); } else { self.do_redo(); }
                        }
                    }

                    ui.add_space(10.0);
                    // Mode tabs inside a clean recessed segmented bar
                    seg_group(ui, |ui| {
                        for (m, label) in [
                            (Mode::SoundAndScript, "Sound and script"),
                            (Mode::Scene, "Scene"),
                            (Mode::Thumbnail, "Thumbnail"),
                            (Mode::Storyboard, "Storyboard"),
                            (Mode::Learn, "Learn"),
                        ] {
                            if seg_tab(ui, label, self.mode == m) {
                                self.mode = m;
                            }
                        }
                    });

                    ui.add_space(6.0);
                    // Global Art Style dropdown
                    let cur_style = style_by_id(&self.proj.video.style);
                    egui::ComboBox::from_id_salt("top_style")
                        .selected_text(RichText::new(cur_style.name).italics().color(TEXT))
                        .width(116.0)
                        .show_ui(ui, |ui| {
                            for st in ART_STYLES {
                                if ui.selectable_label(self.proj.video.style == st.id, format!("{}  —  {}", st.name, st.badge)).clicked() {
                                    self.apply_world_style(st.id);
                                }
                            }
                        });

                    // Aspect Ratio dropdown
                    let aspect_label = match (self.proj.video.width, self.proj.video.height) {
                        (w, h) if w > h * 2 => "Cinema 21:9",
                        (w, h) if w > h => "Horizontal 16:9",
                        (w, h) if h > w => "Vertical 9:16",
                        _ => "Square 1:1",
                    };
                    egui::ComboBox::from_id_salt("top_aspect")
                        .selected_text(aspect_label)
                        .width(122.0)
                        .show_ui(ui, |ui| {
                            for (w, h, lbl) in [
                                (1280, 720, "Horizontal 16:9 (720p)"),
                                (1920, 1080, "Horizontal 16:9 (1080p)"),
                                (1080, 1920, "Vertical 9:16 (Shorts)"),
                                (1080, 1080, "Square 1:1 (Feed)"),
                                (1440, 1080, "Classic 4:3"),
                                (1920, 820, "Cinema 21:9"),
                            ] {
                                if ui.selectable_label(self.proj.video.width == w && self.proj.video.height == h, lbl).clicked() {
                                    self.proj.video.width = w;
                                    self.proj.video.height = h;
                                }
                            }
                        });

                    if soft_button(ui, "Templates").on_hover_text("Load ready-made multi-shot projects").clicked() {
                        self.templates_open = !self.templates_open;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if gold_button(ui, "Export", egui::vec2(84.0, 30.0)).on_hover_text("Export MP4 / AVI / GIF / PNG (Ctrl+E)").clicked() {
                            self.export.open = true;
                        }
                        let any_ai = AgentKind::ALL.iter().any(|&a| connect::is_connected(a));
                        if chip(ui, if any_ai { "● AI Connected" } else { "Connect AI" }, self.ai_connect_open || any_ai) {
                            self.ai_connect_open = !self.ai_connect_open;
                        }
                        if chip(ui, "Grid", self.show_grid) {
                            self.show_grid = !self.show_grid;
                        }
                    });

                    if self.title != title {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(format!("{title} — Directr Studio")));
                        self.title = title;
                    }
                });
            });
    }

    fn templates_window(&mut self, ctx: &egui::Context) {
        if !self.templates_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Project Templates — Made with Directr")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(640.0)
            .show(ctx, |ui| {
                ui.label(RichText::new("Every shot opens live in the editor. Pick one to explore or customize:").color(MUTED));
                ui.add_space(8.0);
                let mut picked = None;
                egui::Grid::new("tpl_grid").num_columns(2).spacing([12.0, 12.0]).show(ui, |ui| {
                    for (idx, tpl) in TEMPLATES.iter().enumerate() {
                        egui::Frame::new().fill(BG2).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
                            ui.set_width(280.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(tpl.name).strong().color(TEXT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(tpl.tag).small().color(ACCENT));
                                });
                            });
                            ui.label(RichText::new(format!("Style: {}", style_by_id(tpl.style).name)).small().color(ORANGE));
                            ui.add_space(4.0);
                            ui.label(RichText::new(tpl.desc).small().color(MUTED));
                            ui.add_space(8.0);
                            if gold_button(ui, "Open Template", egui::vec2(120.0, 26.0)).clicked() {
                                picked = Some(tpl.id);
                            }
                        });
                        if idx % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
                if let Some(id) = picked {
                    self.load_template(id);
                }
            });
        self.templates_open &= open;
    }

    fn ai_connect_window(&mut self, ctx: &egui::Context) {
        if !self.ai_connect_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Connect AI Agents (MCP)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(720.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let status_col = if self.live_bridge.listening { AUDIO_WAVE } else { ORANGE };
                    let status_txt = if self.live_bridge.listening {
                        format!("● Live Studio Bridge active (127.0.0.1:{}) — AI edits appear here live & are undoable", directr::ipc::port())
                    } else {
                        "Live bridge port busy — MCP edits will fall back to TOML files".into()
                    };
                    ui.label(RichText::new(status_txt).small().color(status_col));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if gold_button(ui, "Connect All 3", egui::vec2(116.0, 26.0)).clicked() {
                            let mut ok = 0;
                            let mut err_msg = None;
                            for k in AgentKind::ALL {
                                match connect::connect(k) {
                                    Ok(_) => ok += 1,
                                    Err(e) => err_msg = Some(e),
                                }
                            }
                            if let Some(e) = err_msg {
                                self.say(format!("Connected {ok}/3 (err: {e})"));
                            } else {
                                self.say("Connected Claude Code, Antigravity & Codex!");
                            }
                        }
                    });
                });
                ui.add_space(8.0);

                ui.columns(3, |cols| {
                    for (ci, kind) in AgentKind::ALL.iter().enumerate() {
                        let connected = connect::is_connected(*kind);
                        let path_s = connect::config_path(*kind)
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_else(|| "Unknown".into());
                        egui::Frame::new()
                            .fill(BG2)
                            .stroke(egui::Stroke::new(1.0, if connected { AUDIO_WAVE } else { BORDER_HI }))
                            .corner_radius(9.0)
                            .inner_margin(12.0)
                            .show(&mut cols[ci], |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(kind.name()).strong().size(14.5).color(TEXT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let (lbl, col) = if connected { ("Connected", AUDIO_WAVE) } else { ("Not linked", MUTED2) };
                                        ui.label(RichText::new(lbl).small().strong().color(col));
                                    });
                                });
                                ui.add_space(3.0);
                                ui.label(RichText::new(kind.subtitle()).small().color(MUTED));
                                ui.add_space(6.0);
                                ui.label(RichText::new("CONFIG FILE").small().strong().color(MUTED2));
                                ui.label(RichText::new(&path_s).monospace().small().color(MUTED));
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    let btn_lbl = if connected { "Reconnect" } else { "One-Click Connect" };
                                    if gold_button(ui, btn_lbl, egui::vec2(126.0, 28.0)).clicked() {
                                        match connect::connect(*kind) {
                                            Ok(msg) => self.say(msg),
                                            Err(e) => self.say(format!("Failed: {e}")),
                                        }
                                    }
                                    if connected && soft_button(ui, "Remove").clicked() {
                                        match connect::disconnect(*kind) {
                                            Ok(msg) => self.say(msg),
                                            Err(e) => self.say(format!("Failed: {e}")),
                                        }
                                    }
                                });
                            });
                    }
                });

                ui.add_space(10.0);
                egui::Frame::new().fill(BG0).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("MCP Tools Available to Agents:").strong().small().color(ACCENT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if soft_button(ui, "Copy Example Prompt").clicked() {
                                ui.ctx().copy_text(
                                    "Use the directr MCP tools to turn this script into a 3-shot Documentary video with slow push cameras, highlight text, and Auto-SFX.".into(),
                                );
                                self.say("Copied example AI directing prompt");
                            }
                        });
                    });
                    ui.label(
                        RichText::new("get_project · set_art_style · add_shot · update_shot · delete_shot · add_layer · update_layer · delete_layer · add_sfx · generate_from_script · set_thumbnail · seek_and_export")
                            .monospace()
                            .small()
                            .color(MUTED),
                    );
                });
            });
        self.ai_connect_open &= open;
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for f in dropped {
            let p = f.path().to_path_buf();
            {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let name = p.file_name().map_or("file".into(), |n| n.to_string_lossy().to_string());
                if matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
                    self.media_assets.push(MediaAsset { path: p.clone(), name, folder: self.active_bin.clone(), is_audio: false });
                    self.add_item(Item {
                        kind: "image".into(),
                        file: p.to_string_lossy().into(),
                        w: 0.42,
                        anim: "pop_in".into(),
                        shadow: true,
                        catch_light: true,
                        ..Item::default()
                    });
                    self.say("Dropped image into current shot");
                } else if ext == "wav" {
                    self.media_assets.push(MediaAsset { path: p.clone(), name: name.clone(), folder: self.active_bin.clone(), is_audio: true });
                    self.proj.audio.push(directr::scene::Audio {
                        file: p.to_string_lossy().into(),
                        start: self.t,
                        volume: 1.0,
                        lane: "voice".into(),
                        label: name,
                        ..Default::default()
                    });
                    self.say("Dropped WAV audio onto Voice track");
                }
            }
        }
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        if let Some((msg, at)) = &self.toast {
            if at.elapsed().as_secs_f32() > 3.0 {
                self.toast = None;
                return;
            }
            egui::Area::new(egui::Id::unique("toast")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -320.0]).order(egui::Order::Foreground).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).fill(BG3).stroke(Stroke::new(1.0, ACCENT)).show(ui, |ui| {
                    ui.label(RichText::new(msg).color(GOLD_TEXT));
                });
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
        if !self.bridge_wake_set {
            let wake_ctx = ctx.clone();
            self.live_bridge.set_wakeup(std::sync::Arc::new(move || wake_ctx.request_repaint()));
            self.bridge_wake_set = true;
        }
        if let Some(req) = self.live_bridge.take_pending() {
            self.undo.push(self.proj.clone());
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
            self.redo.clear();
            self.proj = req.project;
            self.last_proj = self.proj.clone();
            self.version += 1;
            if let Some(st) = req.seek {
                self.seek(st);
            }
            self.say(format!("AI: {}", req.note));
        }

        self.tick(&ctx);
        self.poll_tts(&ctx);
        self.shortcuts(&ctx);
        self.handle_dropped_files(&ctx);
        self.top_bar(ui);

        match self.mode {
            Mode::Scene => {
                self.timeline_panel(ui);
                self.left_rail_and_panel(ui);
                self.inspector_panel(ui);
                self.preview_panel(ui);
            }
            Mode::SoundAndScript => self.mode_sound_and_script(ui),
            Mode::Thumbnail => self.mode_thumbnail(ui),
            Mode::Storyboard => self.mode_storyboard(ui),
            Mode::Learn => self.mode_learn(ui),
        }

        self.templates_window(&ctx);
        self.sfx_picker_window(&ctx);
        self.ai_connect_window(&ctx);
        self.customizer_window(&ctx);
        self.export_window(&ctx);
        self.toasts(&ctx);
        self.close_guard(&ctx);
        self.screenshot_mode(&ctx);
        self.track_history(&ctx);
        self.live_bridge.update_snapshot(&self.proj, self.t);
    }
}
