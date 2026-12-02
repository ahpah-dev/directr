//! Ekam/Libra-TTS UI, background auto-installer, and timeline voiceover sync.
use crate::app::{Sel, Studio};
use crate::script;
use crate::theme::*;
use directr::scene::Audio;
use directr::tts::{self, TtsBackend, TtsJob, TtsResult, PACES, STYLES, VOICES};
use eframe::egui::{self, vec2, Color32, Frame, RichText, Stroke};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

enum TtsEvent {
    Log(String),
    InstallDone(Result<(), String>),
    SingleDone(Result<(String, TtsResult, f32), String>),
    BatchDone(Result<Vec<(usize, String, TtsResult)>, String>),
}

pub struct TtsState {
    pub text: String,
    pub voice: usize,
    pub style: usize,
    pub pace: usize,
    pub backend: TtsBackend,
    pub at_playhead: bool,
    pub fit_shots: bool,
    pub installed: bool,
    pub busy: bool,
    pub error: Option<String>,
    pub status: String,
    pub logs: Vec<String>,
    rx: Option<Receiver<TtsEvent>>,
}

impl Default for TtsState {
    fn default() -> Self {
        let installed = tts::is_installed_fast();
        Self {
            text: "In 2007, everything changed with one quiet decision.".into(),
            voice: 0,
            style: 0,
            pace: 0,
            backend: TtsBackend::default_for_host(),
            at_playhead: true,
            fit_shots: true,
            installed,
            busy: false,
            error: None,
            status: if installed {
                "Libra-TTS ready".into()
            } else {
                "Not installed yet — auto-installs on click (~200 MB)".into()
            },
            logs: vec![],
            rx: None,
        }
    }
}

impl TtsState {
    fn push_log(&mut self, line: String) {
        self.status = line.clone();
        self.logs.push(line);
        if self.logs.len() > 80 {
            self.logs.remove(0);
        }
    }
}

impl Studio {
    pub fn poll_tts(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        if let Some(rx) = &self.tts.rx {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        if self.tts.busy {
            ctx.request_repaint_after(Duration::from_millis(80));
        }

        for ev in events {
            match ev {
                TtsEvent::Log(line) => self.tts.push_log(line),
                TtsEvent::InstallDone(res) => {
                    self.tts.busy = false;
                    self.tts.rx = None;
                    match res {
                        Ok(()) => {
                            self.tts.installed = true;
                            self.tts.error = None;
                            self.tts.status = "Ekam/Libra-TTS installed and ready".into();
                            self.say("Libra-TTS installed & ready!");
                        }
                        Err(e) => {
                            self.tts.error = Some(e.clone());
                            self.tts.status = "Install failed".into();
                            self.say("Libra-TTS install failed — check log");
                        }
                    }
                }
                TtsEvent::SingleDone(res) => {
                    self.tts.busy = false;
                    self.tts.rx = None;
                    match res {
                        Ok((label, out, at)) => {
                            self.tts.installed = true;
                            self.tts.error = None;
                            self.tts.status =
                                format!("Added voiceover ({:.2}s)", out.duration_secs);
                            self.proj.audio.push(Audio {
                                file: out.path.to_string_lossy().into(),
                                start: at.max(0.0),
                                volume: 1.0,
                                lane: "voice".into(),
                                label,
                                ..Audio::default()
                            });
                            self.sel = Sel::Audio(self.proj.audio.len() - 1);
                            self.version += 1;
                            self.say(format!("Generated Libra-TTS ({:.2}s)", out.duration_secs));
                        }
                        Err(e) => {
                            self.tts.error = Some(e);
                            self.tts.status = "Synthesis failed".into();
                            self.say("Libra-TTS synthesis failed");
                        }
                    }
                }
                TtsEvent::BatchDone(res) => {
                    self.tts.busy = false;
                    self.tts.rx = None;
                    match res {
                        Ok(clips) => {
                            self.tts.installed = true;
                            self.tts.error = None;
                            // Replace previous auto-generated TTS voiceover clips
                            self.proj
                                .audio
                                .retain(|a| !(a.lane == "voice" && a.label.starts_with("TTS:")));
                            if self.tts.fit_shots {
                                for (si, _, out) in &clips {
                                    if let Some(sc) = self.proj.scenes.get_mut(*si) {
                                        sc.duration = sc.duration.max(out.duration_secs + 0.25);
                                    }
                                }
                            }
                            let count = clips.len();
                            for (si, line, out) in clips {
                                let start: f32 =
                                    self.proj.scenes.iter().take(si).map(|s| s.duration).sum();
                                let short: String = line.chars().take(24).collect();
                                self.proj.audio.push(Audio {
                                    file: out.path.to_string_lossy().into(),
                                    start,
                                    volume: 1.0,
                                    lane: "voice".into(),
                                    label: format!("TTS: {short}"),
                                    ..Audio::default()
                                });
                            }
                            self.version += 1;
                            self.tts.status = format!("Generated {count} voiceover clips");
                            self.say(format!("Added {count} Libra-TTS clips to Voice track"));
                        }
                        Err(e) => {
                            self.tts.error = Some(e);
                            self.tts.status = "Batch narration failed".into();
                            self.say("Batch narration failed");
                        }
                    }
                }
            }
        }
    }

    pub fn start_tts_install(&mut self, ctx: &egui::Context) {
        if self.tts.busy {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.tts.rx = Some(rx);
        self.tts.busy = true;
        self.tts.error = None;
        self.tts.logs.clear();
        self.tts.status = "Installing Ekam/Libra-TTS...".into();
        let backend = self.tts.backend;
        let wake = ctx.clone();

        std::thread::spawn(move || {
            let res = tts::install_with_progress(backend, |line| {
                let _ = tx.send(TtsEvent::Log(line.to_string()));
                wake.request_repaint();
            })
            .map(|_| ());
            let _ = tx.send(TtsEvent::InstallDone(res));
            wake.request_repaint();
        });
    }

    pub fn start_tts_single(&mut self, ctx: &egui::Context, text: String, at: f32) {
        if self.tts.busy || text.trim().is_empty() {
            return;
        }
        let out_path = match tts::make_output_wav_path(&text) {
            Ok(p) => p,
            Err(e) => {
                self.tts.error = Some(e);
                return;
            }
        };
        let voice = VOICES[self.tts.voice.min(VOICES.len() - 1)].to_string();
        let style = STYLES[self.tts.style.min(STYLES.len() - 1)].to_string();
        let pace = PACES[self.tts.pace.min(PACES.len() - 1)].to_string();
        let short: String = text.trim().chars().take(26).collect();
        let label = format!("TTS ({voice}): {short}");

        let (tx, rx) = mpsc::channel();
        self.tts.rx = Some(rx);
        self.tts.busy = true;
        self.tts.error = None;
        self.tts.logs.clear();
        self.tts.status = format!("Synthesizing ({voice}, {style})...");
        let wake = ctx.clone();

        std::thread::spawn(move || {
            let res = tts::synthesize_to_wav(&text, &out_path, &voice, &style, &pace, true, |line| {
                let _ = tx.send(TtsEvent::Log(line.to_string()));
                wake.request_repaint();
            })
            .map(|r| (label, r, at));
            let _ = tx.send(TtsEvent::SingleDone(res));
            wake.request_repaint();
        });
    }

    pub fn start_tts_for_shots(&mut self, ctx: &egui::Context) {
        if self.tts.busy {
            return;
        }
        let voice = VOICES[self.tts.voice.min(VOICES.len() - 1)].to_string();
        let style = STYLES[self.tts.style.min(STYLES.len() - 1)].to_string();
        let pace = PACES[self.tts.pace.min(PACES.len() - 1)].to_string();

        let fallback_lines: Vec<String> = self
            .script
            .split(['.', '!', '?', '\n'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let mut plan: Vec<(usize, String, TtsJob)> = Vec::new();
        for (si, sc) in self.proj.scenes.iter().enumerate() {
            let mut line = sc.script_line.trim().to_string();
            if line.is_empty() {
                let texts: Vec<String> = sc
                    .item
                    .iter()
                    .filter(|it| it.kind == "text" && !it.text.trim().is_empty())
                    .map(|it| it.text.replace(['[', ']'], ""))
                    .collect();
                if !texts.is_empty() {
                    line = texts.join(". ");
                } else if let Some(fb) = fallback_lines.get(si) {
                    line = fb.clone();
                }
            }
            if line.is_empty() {
                continue;
            }
            match tts::make_output_wav_path(&format!("shot_{}_{}", si + 1, line)) {
                Ok(p) => {
                    plan.push((
                        si,
                        line.clone(),
                        TtsJob {
                            text: line,
                            out: p.to_string_lossy().to_string(),
                            voice: voice.clone(),
                            style: style.clone(),
                            pace: pace.clone(),
                        },
                    ));
                }
                Err(e) => {
                    self.tts.error = Some(e);
                    return;
                }
            }
        }

        if plan.is_empty() {
            self.tts.error = Some("No script lines or text found across shots.".into());
            return;
        }

        let jobs: Vec<TtsJob> = plan.iter().map(|(_, _, j)| j.clone()).collect();
        let (tx, rx) = mpsc::channel();
        self.tts.rx = Some(rx);
        self.tts.busy = true;
        self.tts.error = None;
        self.tts.logs.clear();
        self.tts.status = format!("Synthesizing {} shot voiceovers...", jobs.len());
        let wake = ctx.clone();

        std::thread::spawn(move || {
            let res = tts::synthesize_batch(&jobs, true, |line| {
                let _ = tx.send(TtsEvent::Log(line.to_string()));
                wake.request_repaint();
            })
            .map(|results| {
                plan.into_iter()
                    .zip(results)
                    .map(|((si, line, _), out)| (si, line, out))
                    .collect()
            });
            let _ = tx.send(TtsEvent::BatchDone(res));
            wake.request_repaint();
        });
    }

    pub fn build_shots_and_voiceover(&mut self, ctx: &egui::Context) {
        let shots = script::shots(
            &self.script,
            self.script_mood,
            self.script_speed,
            &self.proj.video.style,
        );
        if !shots.is_empty() {
            if self.script_vertical {
                self.proj.video.width = 1080;
                self.proj.video.height = 1920;
            }
            self.proj.scenes = shots;
            self.t = 0.0;
            self.sel = Sel::Scene(0);
            self.auto_sfx();
            self.start_tts_for_shots(ctx);
        }
    }

    pub fn draw_tts_card(&mut self, ui: &mut egui::Ui, script_mode: bool) {
        let ctx = ui.ctx().clone();
        Frame::new()
            .fill(BG2)
            .stroke(Stroke::new(1.0, BORDER_HI))
            .corner_radius(8.0)
            .inner_margin(10.0)
            .show(ui, |ui| {
                // Header + status badge
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Libra-TTS AI Voice").strong().color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (badge, col, fill) = if self.tts.busy {
                            ("Working...", ACCENT, GOLD_FILL)
                        } else if self.tts.installed {
                            ("Ready", AUDIO_WAVE, Color32::from_rgb(20, 44, 42))
                        } else {
                            ("Auto-Install", ORANGE, Color32::from_rgb(48, 28, 14))
                        };
                        Frame::new()
                            .fill(fill)
                            .corner_radius(10.0)
                            .inner_margin(egui::Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.label(RichText::new(badge).small().strong().color(col));
                            });
                    });
                });

                ui.label(
                    RichText::new("Powered by Ekam/Libra-TTS (24 kHz expressive speech)")
                        .small()
                        .color(MUTED),
                );
                ui.add_space(6.0);

                // Auto-install & backend selector
                ui.horizontal(|ui| {
                    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
                    {
                        if chip(ui, "ONNX CPU", self.tts.backend == TtsBackend::Onnx) {
                            self.tts.backend = TtsBackend::Onnx;
                        }
                        if chip(ui, "CUDA GPU", self.tts.backend == TtsBackend::Cuda) {
                            self.tts.backend = TtsBackend::Cuda;
                        }
                    }
                    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
                    {
                        chip(ui, "Apple MLX", true);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn_text = if self.tts.installed {
                            "Reinstall"
                        } else {
                            "Auto-Install"
                        };
                        if ui
                            .add_enabled(!self.tts.busy, egui::Button::new(btn_text))
                            .clicked()
                        {
                            self.start_tts_install(&ctx);
                        }
                    });
                });

                ui.add_space(6.0);
                ui.label(RichText::new("VOICE").small().strong().color(MUTED));
                ui.horizontal_wrapped(|ui| {
                    for (idx, v) in VOICES.iter().enumerate() {
                        if chip(ui, v, self.tts.voice == idx) {
                            self.tts.voice = idx;
                        }
                    }
                });

                ui.add_space(4.0);
                ui.label(RichText::new("STYLE").small().strong().color(MUTED));
                ui.horizontal_wrapped(|ui| {
                    for (idx, s) in STYLES.iter().enumerate() {
                        if chip(ui, s, self.tts.style == idx) {
                            self.tts.style = idx;
                        }
                    }
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("PACE").small().strong().color(MUTED));
                    for (idx, p) in PACES.iter().enumerate() {
                        if chip(ui, p, self.tts.pace == idx) {
                            self.tts.pace = idx;
                        }
                    }
                });

                if !script_mode {
                    ui.add_space(6.0);
                    ui.label(RichText::new("LINE TO SPEAK").small().strong().color(MUTED));
                    ui.add(
                        egui::TextEdit::multiline(&mut self.tts.text)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if chip(ui, "At Playhead", self.tts.at_playhead) {
                            self.tts.at_playhead = true;
                        }
                        if chip(ui, "Shot Start", !self.tts.at_playhead) {
                            self.tts.at_playhead = false;
                        }
                    });
                    ui.add_space(6.0);
                    let empty = self.tts.text.trim().is_empty();
                    ui.add_enabled_ui(!self.tts.busy && !empty, |ui| {
                        if gold_button(
                            ui,
                            "Generate Voiceover -> Voice Track",
                            vec2(ui.available_width(), 32.0),
                        )
                        .clicked()
                        {
                            let at = if self.tts.at_playhead {
                                self.t
                            } else {
                                let si = self.target_scene();
                                self.proj.scenes.iter().take(si).map(|s| s.duration).sum()
                            };
                            let text = self.tts.text.clone();
                            self.start_tts_single(&ctx, text, at);
                        }
                    });
                }

                ui.add_space(6.0);
                pro_checkbox(ui, &mut self.tts.fit_shots, "Auto-fit shot durations to voiceover");
                ui.add_enabled_ui(!self.tts.busy, |ui| {
                    let btn_label = if script_mode {
                        "Generate Libra-TTS for All Shots"
                    } else {
                        "Narrate All Shots from Script"
                    };
                    if script_mode {
                        if gold_button(ui, btn_label, vec2(ui.available_width(), 32.0)).clicked() {
                            self.start_tts_for_shots(&ctx);
                        }
                    } else if ui
                        .add_sized([ui.available_width(), 28.0], egui::Button::new(btn_label))
                        .clicked()
                    {
                        self.start_tts_for_shots(&ctx);
                    }
                });

                if self.tts.busy {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(&self.tts.status).small().color(ACCENT));
                    });
                } else if let Some(err) = &self.tts.error {
                    ui.add_space(6.0);
                    Frame::new()
                        .fill(DANGER_FILL)
                        .corner_radius(6.0)
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new(err).small().color(DANGER_TEXT));
                        });
                } else if !self.tts.status.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&self.tts.status).small().color(MUTED));
                }

                if !self.tts.logs.is_empty() && (self.tts.busy || self.tts.error.is_some()) {
                    ui.add_space(4.0);
                    Frame::new()
                        .fill(BG0)
                        .corner_radius(6.0)
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(84.0)
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    for l in &self.tts.logs {
                                        ui.label(RichText::new(l).small().color(MUTED));
                                    }
                                });
                        });
                }
            });
    }
}
