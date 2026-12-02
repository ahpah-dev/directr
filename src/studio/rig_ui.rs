//! Character rigging inspector, pose presets, rig keyframes, IK bone gizmos & pen-tool mask editor.
use crate::app::{LayerTab, Sel, Studio};
use crate::theme::*;
use directr::rig::{
    eval_pose, pose_preset, solve_2bone_ik, solve_fk, RigKeyframe, EXPRESSIONS, POSE_PRESETS,
    RIG_EASES,
};
use directr::scene::{item_pos, view};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Pos2, Rect, RichText, Sense, Stroke};

impl Studio {
    pub fn rig_tab_ui(&mut self, ui: &mut egui::Ui, i: usize, j: usize) {
        let v = view(&self.proj, self.t);
        let sc_dur = self.proj.scenes[i].duration;
        let it = &mut self.proj.scenes[i].item[j];
        if it.kind != "character" {
            ui.label(
                RichText::new("Select a Character layer (Man in suit, Detective, Presenter, Silhouette, or Dino Director) to pose & rig bones.")
                    .small()
                    .color(MUTED),
            );
            return;
        }

        pro_checkbox(ui, &mut self.show_rig_gizmos, "Show on-screen IK bone handles");
        ui.label(
            RichText::new("Drag yellow hand/foot/head handles on canvas for live 2-bone IK.")
                .small()
                .color(MUTED),
        );
        ui.add_space(4.0);

        ui.label(RichText::new("EXPRESSION & VOICE").small().strong().color(MUTED));
        ui.horizontal_wrapped(|ui| {
            for (id, name) in EXPRESSIONS {
                if chip(ui, name, it.rig.expression == *id) {
                    it.rig.expression = (*id).into();
                }
            }
        });
        pro_checkbox(ui, &mut it.rig.lip_sync, "Auto lip-sync mouth to Voice track");
        ui.add_space(5.0);

        ui.label(RichText::new("POSE PRESETS").small().strong().color(MUTED));
        ui.horizontal_wrapped(|ui| {
            for (id, name) in POSE_PRESETS {
                if soft_button(ui, name).clicked() {
                    let mut np = pose_preset(id);
                    np.lip_sync = it.rig.lip_sync;
                    it.rig = np;
                }
            }
        });
        ui.add_space(6.0);

        // Rig Keyframes
        ui.horizontal(|ui| {
            ui.label(RichText::new(&format!("RIG KEYFRAMES ({})", it.rig_keys.len())).small().strong().color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if gold_button(ui, "+ Key Pose", vec2(84.0, 22.0)).clicked() {
                    let kf_t = if v.idx == i { v.st } else { 0.0 };
                    let pose_now = eval_pose(&it.rig, &it.rig_keys, "none", kf_t);
                    it.rig_keys.retain(|k| (k.time - kf_t).abs() > 0.08);
                    it.rig_keys.push(RigKeyframe {
                        time: kf_t.clamp(0.0, sc_dur),
                        pose: pose_now,
                        ease: "spring".into(),
                    });
                    it.rig_keys.sort_by(|a, b| a.time.total_cmp(&b.time));
                }
            });
        });

        let mut jump_to = None;
        let mut del_kf = None;
        for (ki, kf) in it.rig_keys.iter_mut().enumerate() {
            Frame::new()
                .fill(BG1)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(6.0)
                .inner_margin(5.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new(format!("{:.2}s", kf.time)).monospace().small().color(ACCENT)).clicked() {
                            jump_to = Some(kf.time);
                        }
                        for (eid, ename) in RIG_EASES {
                            if chip(ui, ename, kf.ease == *eid) {
                                kf.ease = (*eid).into();
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                del_kf = Some(ki);
                            }
                        });
                    });
                });
        }
        if let Some(ki) = del_kf {
            it.rig_keys.remove(ki);
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("BONE JOINTS (FK / IK)").small().strong().color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if soft_button(ui, "Reset Pose").clicked() {
                    let ls = it.rig.lip_sync;
                    it.rig = Default::default();
                    it.rig.lip_sync = ls;
                }
            });
        });
        slider_reset(ui, "Torso lean", &mut it.rig.torso_lean, -45.0..=45.0, 0.0, "°", 0);
        slider_reset(ui, "Head tilt", &mut it.rig.head_rot, -45.0..=45.0, 0.0, "°", 0);
        slider_reset(ui, "Crouch / lift", &mut it.rig.hip_y, -0.25..=0.25, 0.0, "", 2);
        slider_reset(ui, "L shoulder", &mut it.rig.l_shoulder, -175.0..=175.0, 14.0, "°", 0);
        slider_reset(ui, "L elbow", &mut it.rig.l_elbow, -155.0..=155.0, -12.0, "°", 0);
        slider_reset(ui, "R shoulder", &mut it.rig.r_shoulder, -175.0..=175.0, -14.0, "°", 0);
        slider_reset(ui, "R elbow", &mut it.rig.r_elbow, -155.0..=155.0, 12.0, "°", 0);
        slider_reset(ui, "L hip", &mut it.rig.l_hip, -120.0..=120.0, 4.0, "°", 0);
        slider_reset(ui, "L knee", &mut it.rig.l_knee, -135.0..=135.0, 2.0, "°", 0);
        slider_reset(ui, "R hip", &mut it.rig.r_hip, -120.0..=120.0, -4.0, "°", 0);
        slider_reset(ui, "R knee", &mut it.rig.r_knee, -135.0..=135.0, -2.0, "°", 0);

        if let Some(jt) = jump_to {
            let off = self.scene_start_time(i);
            self.seek(off + jt);
        }
    }

    pub fn pen_mask_section(&mut self, ui: &mut egui::Ui, i: usize, j: usize) {
        let it = &mut self.proj.scenes[i].item[j];
        ui.add_space(6.0);
        ui.label(RichText::new("PEN MASK / CUTOUT").small().strong().color(MUTED));
        ui.horizontal(|ui| {
            let lbl = if self.mask_edit_mode {
                "✓ Done Editing Mask"
            } else if it.mask.is_empty() {
                "Draw Polygon Mask"
            } else {
                "Edit Mask Points"
            };
            if chip(ui, lbl, self.mask_edit_mode) {
                self.mask_edit_mode = !self.mask_edit_mode;
                self.pen_draw_mode = false;
            }
            if !it.mask.is_empty() && soft_button(ui, "Clear").clicked() {
                it.mask.clear();
                self.mask_edit_mode = false;
            }
        });
        if !it.mask.is_empty() || self.mask_edit_mode {
            pro_checkbox(ui, &mut it.mask_invert, "Invert mask (punch-out hole)");
            ui.label(
                RichText::new(format!(
                    "{} vertices — click stage to add points, drag yellow dots to move.",
                    it.mask.len()
                ))
                .small()
                .color(MUTED),
            );
        }
    }

    /// Renders interactive skeleton IK/FK gizmos + pen/mask vertex handles on the preview canvas.
    pub fn preview_rig_and_pen_gizmos(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let v = view(&self.proj, self.t);
        if v.idx >= self.proj.scenes.len() {
            return;
        }
        let (w, h) = (
            self.proj.video.width.max(1) as f32,
            self.proj.video.height.max(1) as f32,
        );
        let k = w / 640.0;
        let painter = ui.painter_at(rect);

        // 1. Character Skeleton IK Bone Gizmos
        if let Sel::Item(si, sj) = self.sel {
            if si == v.idx
                && sj < self.proj.scenes[si].item.len()
                && self.proj.scenes[si].item[sj].kind == "character"
                && (self.layer_tab == LayerTab::Rig || self.show_rig_gizmos)
                && !self.pen_draw_mode
                && !self.mask_edit_mode
            {
                let sc = &self.proj.scenes[si];
                let it = &sc.item[sj];
                let (x, y) = item_pos(sc, it, v.st, w, h);
                let pz = (v.z + it.depth * 0.08 * (v.z - 1.0)).max(0.2);
                let tx_d = |px: f32| (px - v.cx) * pz + w / 2.0;
                let ty_d = |py: f32| (py - v.cy) * pz + h / 2.0;
                let (sx, sy) = (tx_d(x), ty_d(y));
                let depth_scale = (1.0 + it.depth * 0.12).clamp(0.35, 2.2);
                let u = 96.0 * depth_scale * v.z * k;
                let flip = if it.mirror { -1.0 } else { 1.0 };
                let body_w = it
                    .palette
                    .get("body_width")
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let head_sc = it
                    .palette
                    .get("head_scale")
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let base_angle = (it.rotation + v.rot).to_radians();
                let active_pose = eval_pose(&it.rig, &it.rig_keys, &it.action, v.st);
                let sk = solve_fk(sx, sy, u, body_w, head_sc, flip, base_angle, &active_pose);

                let to_scr = |c_pt: (f32, f32)| -> Pos2 {
                    pos2(
                        rect.left() + (c_pt.0 / w) * rect.width(),
                        rect.top() + (c_pt.1 / h) * rect.height(),
                    )
                };
                let to_canv = |s_pt: Pos2| -> (f32, f32) {
                    (
                        ((s_pt.x - rect.left()) / rect.width()) * w,
                        ((s_pt.y - rect.top()) / rect.height()) * h,
                    )
                };

                // Paint skeleton bone overlay
                let bone_col = Color32::from_rgba_unmultiplied(34, 211, 238, 190);
                let limb_stroke = Stroke::new(1.8, bone_col);
                for (a, b) in [
                    (sk.hip_root, sk.chest),
                    (sk.chest, sk.neck),
                    (sk.neck, sk.head),
                    (sk.l_shoulder, sk.l_elbow),
                    (sk.l_elbow, sk.l_hand),
                    (sk.r_shoulder, sk.r_elbow),
                    (sk.r_elbow, sk.r_hand),
                    (sk.l_hip, sk.l_knee),
                    (sk.l_knee, sk.l_foot),
                    (sk.r_hip, sk.r_knee),
                    (sk.r_knee, sk.r_foot),
                ] {
                    painter.line_segment([to_scr(a), to_scr(b)], limb_stroke);
                }

                // Passive intermediate joints
                for jt in [sk.l_elbow, sk.r_elbow, sk.l_knee, sk.r_knee, sk.chest] {
                    painter.circle_filled(to_scr(jt), 3.5, bone_col);
                }

                // Interactive draggable IK control handles (Hands, Feet, Head)
                let handles = [
                    (0usize, "L Hand", sk.l_hand, ACCENT),
                    (1, "R Hand", sk.r_hand, ACCENT),
                    (2, "L Foot", sk.l_foot, Color32::from_rgb(52, 211, 153)),
                    (3, "R Foot", sk.r_foot, Color32::from_rgb(52, 211, 153)),
                    (4, "Head", sk.head, Color32::from_rgb(244, 114, 182)),
                ];

                let mut drag_update: Option<(usize, (f32, f32))> = None;
                for (hid, tip, hpt, col) in handles {
                    let sp = to_scr(hpt);
                    let hr = Rect::from_center_size(sp, vec2(18.0, 18.0));
                    let hresp = ui.interact(hr, egui::Id::unique(("rig_ik", si, sj, hid)), Sense::drag());
                    painter.circle_filled(sp, if hresp.hovered() || hresp.dragged() { 7.5 } else { 5.5 }, col);
                    painter.circle_stroke(sp, 7.5, Stroke::new(1.3, Color32::from_rgb(12, 12, 16)));
                    if hresp.dragged() {
                        if let Some(ptr) = hresp.interact_pointer_pos() {
                            drag_update = Some((hid, to_canv(ptr)));
                        }
                    }
                    hresp.on_hover_text(format!("Drag IK: {tip}"));
                }

                if let Some((hid, target)) = drag_update {
                    let it_mut = &mut self.proj.scenes[si].item[sj];
                    // Pick pose target: active nearby rig keyframe if present, else base rig
                    let pose_mut = if let Some(kf) = it_mut
                        .rig_keys
                        .iter_mut()
                        .find(|k| (k.time - v.st).abs() <= 0.15)
                    {
                        &mut kf.pose
                    } else {
                        &mut it_mut.rig
                    };
                    match hid {
                        0 => {
                            let (sh, el) = solve_2bone_ik(
                                sk.l_shoulder,
                                target,
                                sk.upper_arm,
                                sk.forearm,
                                1.0,
                                flip,
                                pose_mut.torso_lean,
                                base_angle,
                            );
                            pose_mut.l_shoulder = sh;
                            pose_mut.l_elbow = el;
                        }
                        1 => {
                            let (sh, el) = solve_2bone_ik(
                                sk.r_shoulder,
                                target,
                                sk.upper_arm,
                                sk.forearm,
                                -1.0,
                                flip,
                                pose_mut.torso_lean,
                                base_angle,
                            );
                            pose_mut.r_shoulder = sh;
                            pose_mut.r_elbow = el;
                        }
                        2 => {
                            let (hp, kn) = solve_2bone_ik(
                                sk.l_hip,
                                target,
                                sk.thigh,
                                sk.shin,
                                -1.0,
                                flip,
                                0.0,
                                base_angle,
                            );
                            pose_mut.l_hip = hp;
                            pose_mut.l_knee = kn;
                        }
                        3 => {
                            let (hp, kn) = solve_2bone_ik(
                                sk.r_hip,
                                target,
                                sk.thigh,
                                sk.shin,
                                1.0,
                                flip,
                                0.0,
                                base_angle,
                            );
                            pose_mut.r_hip = hp;
                            pose_mut.r_knee = kn;
                        }
                        4 => {
                            let dx = (target.0 - sk.neck.0) * flip;
                            let dy = sk.neck.1 - target.1;
                            let aim = dx.atan2(dy.max(4.0)).to_degrees();
                            pose_mut.head_rot = (aim - pose_mut.torso_lean).clamp(-45.0, 45.0);
                        }
                        _ => {}
                    }
                }
            }
        }

        // 2. Interactive Pen Shape / Layer Polygon Mask Vertex Handles
        let editing_pen = matches!(self.sel, Sel::Item(si, sj) if si == v.idx && self.proj.scenes[si].item.get(sj).is_some_and(|it| it.kind == "pen"));
        if self.pen_draw_mode || self.mask_edit_mode || editing_pen {
            if let Sel::Item(si, sj) = self.sel {
                if si == v.idx && sj < self.proj.scenes[si].item.len() {
                    let use_mask = self.mask_edit_mode || !editing_pen;
                    let pts_len = {
                        let it = &self.proj.scenes[si].item[sj];
                        if use_mask { it.mask.len() } else { it.points.len() }
                    };
                    // Draw edges & draggable vertices
                    let mut dragged_pt: Option<(usize, [f32; 2])> = None;
                    for pi in 0..pts_len {
                        let pt_norm = {
                            let it = &self.proj.scenes[si].item[sj];
                            if use_mask { it.mask[pi] } else { it.points[pi] }
                        };
                        let nxt_norm = {
                            let it = &self.proj.scenes[si].item[sj];
                            let list = if use_mask { &it.mask } else { &it.points };
                            list[(pi + 1) % pts_len]
                        };
                        let p0 = self.world_to_screen(rect, pt_norm[0], pt_norm[1]);
                        let p1 = self.world_to_screen(rect, nxt_norm[0], nxt_norm[1]);
                        if pi + 1 < pts_len || use_mask || self.proj.scenes[si].item[sj].closed {
                            painter.line_segment([p0, p1], Stroke::new(1.5, Color32::from_rgb(34, 211, 238)));
                        }
                        let vr = Rect::from_center_size(p0, vec2(14.0, 14.0));
                        let vresp = ui.interact(vr, egui::Id::unique(("poly_v", si, sj, pi, use_mask)), Sense::drag());
                        painter.circle_filled(p0, 5.0, ACCENT);
                        painter.circle_stroke(p0, 5.5, Stroke::new(1.0, BG0));
                        if vresp.dragged() {
                            if let Some(ptr) = vresp.interact_pointer_pos() {
                                let nx = ((ptr.x - rect.left()) / rect.width()).clamp(-0.1, 1.1);
                                let ny = ((ptr.y - rect.top()) / rect.height()).clamp(-0.1, 1.1);
                                dragged_pt = Some((pi, [nx, ny]));
                            }
                        }
                    }
                    if let Some((pi, np)) = dragged_pt {
                        let it = &mut self.proj.scenes[si].item[sj];
                        if use_mask && pi < it.mask.len() {
                            it.mask[pi] = np;
                        } else if !use_mask && pi < it.points.len() {
                            it.points[pi] = np;
                        }
                    }

                    // Click canvas to append a vertex when drawing/masking
                    if self.pen_draw_mode || self.mask_edit_mode {
                        let add_resp = ui.interact(rect, egui::Id::unique("pen_canvas_click"), Sense::click());
                        painter.text(
                            pos2(rect.center().x, rect.top() + 18.0),
                            Align2::CENTER_TOP,
                            if use_mask {
                                "MASK EDIT MODE: Click anywhere on canvas to add mask vertices · Press Esc when done"
                            } else {
                                "PEN TOOL: Click canvas to drop vertices · Press Esc when done"
                            },
                            FontId::proportional(12.0),
                            ACCENT,
                        );
                        if add_resp.clicked() {
                            if let Some(ptr) = add_resp.interact_pointer_pos() {
                                let nx = ((ptr.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                                let ny = ((ptr.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
                                let it = &mut self.proj.scenes[si].item[sj];
                                if use_mask {
                                    it.mask.push([nx, ny]);
                                } else {
                                    it.points.push([nx, ny]);
                                }
                            }
                        }
                        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                            self.pen_draw_mode = false;
                            self.mask_edit_mode = false;
                        }
                    }
                }
            }
        }
    }
}
