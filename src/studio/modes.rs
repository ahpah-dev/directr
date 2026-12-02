//! Additional Dinoctor workspace modes: Sound & script, Thumbnail Studio, Storyboard, and Learn.
use crate::app::{Mode, PropTarget, Sel, Studio};
use crate::script;
use crate::theme::*;
use directr::scene::Audio;
use directr::styles::{CAMERA_PRESETS, LIGHT_PRESETS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Rect, RichText, Sense, Stroke};

impl Studio {
    pub fn mode_sound_and_script(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG0).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.columns(2, |cols| {
                    // Left column: Script-to-Shotlist generator
                    Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).corner_radius(10.0).inner_margin(14.0).show(&mut cols[0], |ui| {
                        ui.label(RichText::new("Sound and Script").heading().color(ACCENT));
                        ui.label(RichText::new("Paste your narration. Each sentence becomes a timed, directed shot with camera, lighting, and captions.").small().color(MUTED));
                        ui.add_space(8.0);
                        ui.add(egui::TextEdit::multiline(&mut self.script).desired_rows(11).desired_width(f32::INFINITY));
                        ui.add_space(8.0);

                        ui.label(RichText::new("MOOD").small().strong().color(MUTED));
                        ui.horizontal_wrapped(|ui| {
                            for (k, m) in script::MOODS.iter().enumerate() {
                                if chip(ui, m, self.script_mood == k) {
                                    self.script_mood = k;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("VOICE SPEED").small().strong().color(MUTED));
                            for (k, (n, _)) in script::SPEEDS.iter().enumerate() {
                                if chip(ui, n, self.script_speed == k) {
                                    self.script_speed = k;
                                }
                            }
                        });
                        ui.checkbox(&mut self.script_vertical, "Vertical video (9:16, YouTube Shorts / Reels)");
                        ui.add_space(8.0);
                        let empty = self.script.trim().is_empty();
                        ui.horizontal_wrapped(|ui| {
                            if ui.add_enabled(!empty, egui::Button::new(RichText::new("Build Shots + Auto-SFX").strong().color(BG0)).fill(ACCENT).min_size(vec2(170.0, 32.0))).clicked() {
                                let shots = script::shots(&self.script, self.script_mood, self.script_speed, &self.proj.video.style);
                                if !shots.is_empty() {
                                    if self.script_vertical {
                                        self.proj.video.width = 1080;
                                        self.proj.video.height = 1920;
                                    }
                                    self.proj.scenes = shots;
                                    self.t = 0.0;
                                    self.sel = Sel::Scene(0);
                                    self.auto_sfx();
                                    self.mode = Mode::Scene;
                                }
                            }
                            if ui.add_enabled(!empty && !self.tts.busy, egui::Button::new(RichText::new("Build + Libra-TTS Voice").strong().color(BG0)).fill(GOLD_HOVER).min_size(vec2(175.0, 32.0))).clicked() {
                                let ctx = ui.ctx().clone();
                                self.build_shots_and_voiceover(&ctx);
                            }
                            if ui.add_enabled(!empty, egui::Button::new("Append Shots")).clicked() {
                                let shots = script::shots(&self.script, self.script_mood, self.script_speed, &self.proj.video.style);
                                self.proj.scenes.extend(shots);
                                self.say("Appended shots from script");
                            }
                        });
                    });

                    // Right column: Hook Score + Libra-TTS + Audio Lanes
                    egui::ScrollArea::vertical().show(&mut cols[1], |ui| {
                        self.draw_tts_card(ui, true);
                        ui.add_space(10.0);
                        let (score, tips) = self.compute_hook_score();
                        Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).corner_radius(10.0).inner_margin(14.0).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Opening Hook Check").heading().color(TEXT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let col = if score >= 75 { ACCENT } else { ORANGE };
                                    ui.label(RichText::new(format!("{score} / 100")).strong().size(18.0).color(col));
                                });
                            });
                            ui.add(egui::ProgressBar::new(score as f32 / 100.0).fill(ACCENT));
                            ui.add_space(6.0);
                            for (ok, tip) in tips {
                                let mark = if ok { "✓" } else { "!" };
                                let col = if ok { AUDIO_WAVE } else { ORANGE };
                                ui.label(RichText::new(format!("{mark}  {tip}")).small().color(col));
                            }
                        });

                        ui.add_space(10.0);
                        Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).corner_radius(10.0).inner_margin(14.0).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Audio Tracks").heading().color(TEXT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("+ Voice WAV").clicked() {
                                        if let Some(f) = rfd::FileDialog::new().add_filter("WAV", &["wav"]).pick_file() {
                                            let label = f.file_name().map_or("Voice".into(), |n| n.to_string_lossy().to_string());
                                            self.proj.audio.push(Audio { file: f.to_string_lossy().into(), start: 0.0, volume: 1.0, lane: "voice".into(), label, ..Audio::default() });
                                        }
                                    }
                                    if ui.button("+ Music WAV").clicked() {
                                        if let Some(f) = rfd::FileDialog::new().add_filter("WAV", &["wav"]).pick_file() {
                                            let label = f.file_name().map_or("Music".into(), |n| n.to_string_lossy().to_string());
                                            self.proj.audio.push(Audio { file: f.to_string_lossy().into(), start: 0.0, volume: 0.35, lane: "music".into(), label, ..Audio::default() });
                                        }
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            if self.proj.audio.is_empty() {
                                ui.label(RichText::new("No audio clips yet. Import WAV voiceovers or click Auto-SFX.").color(MUTED));
                            } else {
                                let mut del = None;
                                for (k, a) in self.proj.audio.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(a.lane.to_uppercase()).small().color(ACCENT));
                                        let name = if !a.label.is_empty() { &a.label } else { &a.sfx };
                                        ui.label(RichText::new(name).color(TEXT));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.button("✕").clicked() {
                                                del = Some(k);
                                            }
                                            ui.add(egui::Slider::new(&mut a.volume, 0.0..=1.5).show_value(false));
                                            ui.label(RichText::new(format!("{:.1}s", a.start)).small().color(MUTED));
                                        });
                                    });
                                }
                                if let Some(k) = del {
                                    self.proj.audio.remove(k);
                                }
                            }
                        });
                    });
                });
            });
    }

    fn compute_hook_score(&self) -> (u32, Vec<(bool, &'static str)>) {
        let mut score = 20u32;
        let mut tips = vec![];
        let first = &self.proj.scenes[0];
        let fast_cut = first.duration <= 5.0;
        if fast_cut {
            score += 20;
        }
        tips.push((fast_cut, "First shot under 5s keeps opening pacing tight"));
        let has_cam = first.camera != "static" || !first.keyframes.is_empty();
        if has_cam {
            score += 20;
        }
        tips.push((has_cam, "Camera movement in Shot 1 creates immediate motion"));
        let has_text = first.item.iter().any(|it| it.kind == "text");
        if has_text {
            score += 20;
        }
        tips.push((has_text, "On-screen headline or caption anchors the viewer's eye"));
        let has_sfx = self.proj.audio.iter().any(|a| a.start < 1.5);
        if has_sfx {
            score += 20;
        }
        tips.push((has_sfx, "Audio cue or SFX in the first 1.5s grabs attention"));
        (score, tips)
    }

    pub fn mode_storyboard(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG0).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Storyboard").heading().color(ACCENT));
                    ui.label(RichText::new(format!("{} shots · {:.1}s total", self.proj.scenes.len(), self.total())).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if gold_button(ui, "+ Add Shot", vec2(96.0, 28.0)).clicked() {
                            self.add_scene(Default::default());
                        }
                    });
                });
                ui.add_space(10.0);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    let cols = ((ui.available_width() / 290.0).floor() as usize).max(1);
                    let mut action: Option<(usize, u8)> = None; // 0=open, 1=left, 2=right, 3=dup, 4=del
                    let n = self.proj.scenes.len();
                    egui::Grid::new("sb_grid").num_columns(cols).spacing([12.0, 12.0]).show(ui, |ui| {
                        for i in 0..n {
                            let sc = &self.proj.scenes[i];
                            Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER_HI)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
                                ui.set_width(270.0);
                                let (tr, resp) = ui.allocate_exact_size(vec2(266.0, 148.0), Sense::click());
                                if let Some(Some(tex)) = self.thumbs.get(i) {
                                    ui.painter().image(tex.id(), tr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                                } else {
                                    ui.painter().rect_filled(tr, 5.0, BG2);
                                }
                                let badge = Rect::from_min_size(tr.min + vec2(6.0, 6.0), vec2(58.0, 18.0));
                                ui.painter().rect_filled(badge, 4.0, Color32::from_black_alpha(190));
                                ui.painter().text(badge.center(), Align2::CENTER_CENTER, format!("Shot {}", i + 1), FontId::proportional(11.0), ACCENT);
                                if resp.clicked() {
                                    action = Some((i, 0));
                                }

                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{:.1}s · {}", sc.duration, sc.camera)).strong().size(12.0).color(TEXT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(RichText::new(&sc.light).small().color(ORANGE));
                                    });
                                });
                                if !sc.script_line.is_empty() {
                                    ui.label(RichText::new(&sc.script_line).small().color(MUTED));
                                } else {
                                    ui.label(RichText::new(format!("{} layers · {}", sc.item.len(), sc.transition)).small().color(MUTED));
                                }
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if ui.button("Edit").clicked() {
                                        action = Some((i, 0));
                                    }
                                    if ui.add_enabled(i > 0, egui::Button::new("←")).clicked() {
                                        action = Some((i, 1));
                                    }
                                    if ui.add_enabled(i + 1 < n, egui::Button::new("→")).clicked() {
                                        action = Some((i, 2));
                                    }
                                    if ui.button("Dup").clicked() {
                                        action = Some((i, 3));
                                    }
                                    if ui.add_enabled(n > 1, egui::Button::new("Del")).clicked() {
                                        action = Some((i, 4));
                                    }
                                });
                            });
                            if i % cols == cols - 1 {
                                ui.end_row();
                            }
                        }
                    });
                    if let Some((i, act)) = action {
                        match act {
                            0 => {
                                let t = self.scene_start_time(i) + 0.1;
                                self.seek(t);
                                self.sel = Sel::Scene(i);
                                self.mode = Mode::Scene;
                            }
                            1 => {
                                self.proj.scenes.swap(i, i - 1);
                            }
                            2 => {
                                self.proj.scenes.swap(i, i + 1);
                            }
                            3 => {
                                let c = self.proj.scenes[i].clone();
                                self.proj.scenes.insert(i + 1, c);
                            }
                            4 => {
                                self.proj.scenes.remove(i);
                            }
                            _ => {}
                        }
                    }
                });
            });
    }

    pub fn mode_learn(&mut self, ui: &mut egui::Ui) {
        let feelings = ["All", "Powerful", "Small or alone", "Tense", "Scary", "Exciting", "Calm", "Dreamy", "A big reveal", "Opening", "Ending"];
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG0).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Learn to Direct").heading().color(ACCENT));
                    ui.label(RichText::new("Pick how you want a shot to feel, then apply the directing setup in one click.").color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if gold_button(ui, "Back to Scene", vec2(110.0, 28.0)).clicked() {
                            self.mode = Mode::Scene;
                        }
                    });
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    for (k, tab) in ["Camera", "Lighting", "Actions"].iter().enumerate() {
                        if chip(ui, tab, self.learn_tab == k) {
                            self.learn_tab = k;
                        }
                    }
                });
                ui.add_space(4.0);
                if self.learn_tab == 0 {
                    ui.horizontal_wrapped(|ui| {
                        for (fi, f) in feelings.iter().enumerate() {
                            if chip(ui, f, self.learn_feeling == fi) {
                                self.learn_feeling = fi;
                            }
                        }
                    });
                }
                ui.add_space(8.0);

                let si = self.target_scene();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let cols = ((ui.available_width() / 300.0).floor() as usize).max(1);
                    match self.learn_tab {
                        0 => {
                            let want = feelings[self.learn_feeling];
                            let filtered: Vec<_> = CAMERA_PRESETS.iter().filter(|c| want == "All" || c.feeling == want).collect();
                            egui::Grid::new("learn_cam").num_columns(cols).spacing([10.0, 10.0]).show(ui, |ui| {
                                for (idx, cam) in filtered.iter().enumerate() {
                                    Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
                                        ui.set_width(280.0);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(cam.name).strong().color(TEXT));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.label(RichText::new(cam.feeling).small().color(ORANGE));
                                            });
                                        });
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(cam.desc).small().color(MUTED));
                                        ui.add_space(8.0);
                                        if gold_button(ui, &format!("Apply to Shot {}", si + 1), vec2(130.0, 26.0)).clicked() {
                                            self.proj.scenes[si].camera = cam.id.into();
                                            self.proj.scenes[si].keyframes.clear();
                                            self.mode = Mode::Scene;
                                            self.prop_target = PropTarget::Camera;
                                            self.say(format!("Applied camera: {}", cam.name));
                                        }
                                    });
                                    if idx % cols == cols - 1 {
                                        ui.end_row();
                                    }
                                }
                            });
                        }
                        1 => {
                            egui::Grid::new("learn_light").num_columns(cols).spacing([10.0, 10.0]).show(ui, |ui| {
                                for (idx, lp) in LIGHT_PRESETS.iter().enumerate() {
                                    Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
                                        ui.set_width(280.0);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(lp.name).strong().color(TEXT));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.label(RichText::new(lp.category).small().color(ACCENT));
                                            });
                                        });
                                        ui.label(RichText::new(format!("Pattern: {} · Ambient {:.0}%", lp.pattern, lp.ambient * 100.0)).small().color(MUTED));
                                        ui.add_space(8.0);
                                        if gold_button(ui, &format!("Apply to Shot {}", si + 1), vec2(130.0, 26.0)).clicked() {
                                            let sc = &mut self.proj.scenes[si];
                                            sc.light = lp.id.into();
                                            sc.light_pos = lp.pos;
                                            sc.light_color = lp.color.into();
                                            sc.light_intensity = lp.intensity;
                                            sc.light_ambient = lp.ambient;
                                            sc.light_radius = lp.radius;
                                            sc.light_pattern = lp.pattern.into();
                                            self.mode = Mode::Scene;
                                            self.prop_target = PropTarget::Light;
                                            self.say(format!("Applied light: {}", lp.name));
                                        }
                                    });
                                    if idx % cols == cols - 1 {
                                        ui.end_row();
                                    }
                                }
                            });
                        }
                        _ => {
                            let acts = [
                                ("head_tilt", "Head Tilt", "Subtle curious lean for documentary portraits."),
                                ("sway", "Gentle Sway", "Natural breathing motion so characters feel alive."),
                                ("walk", "Walk", "Steady stride across the scene path."),
                                ("run", "Run", "Urgent fast movement for chases & tension."),
                                ("jump", "Jump", "Energetic leap for excitement or surprise."),
                                ("wave", "Wave", "Friendly greeting gesture for presenters."),
                                ("point", "Point", "Directs viewer focus toward charts or evidence."),
                                ("slump", "Slump", "Defeated posture for sad or dramatic beats."),
                                ("victory", "Victory", "Raised arms celebration for big wins."),
                            ];
                            egui::Grid::new("learn_acts").num_columns(cols).spacing([10.0, 10.0]).show(ui, |ui| {
                                for (idx, (id, name, desc)) in acts.iter().enumerate() {
                                    Frame::new().fill(BG1).stroke(Stroke::new(1.0, BORDER)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
                                        ui.set_width(280.0);
                                        ui.label(RichText::new(*name).strong().color(TEXT));
                                        ui.label(RichText::new(*desc).small().color(MUTED));
                                        ui.add_space(8.0);
                                        if gold_button(ui, "Apply to Selected Layer", vec2(150.0, 26.0)).clicked() {
                                            if let Sel::Item(i, j) = self.sel {
                                                if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() {
                                                    self.proj.scenes[i].item[j].action = (*id).into();
                                                    self.mode = Mode::Scene;
                                                    self.say(format!("Applied action: {name}"));
                                                }
                                            } else {
                                                self.say("Select a character or layer first");
                                            }
                                        }
                                    });
                                    if idx % cols == cols - 1 {
                                        ui.end_row();
                                    }
                                }
                            });
                        }
                    }
                });
            });
    }
}
