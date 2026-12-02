//! Visual Sprite & Character Customizer: interactive pixel painter + wardrobe/proportion editor.
use crate::app::{Sel, Studio};
use crate::theme::*;
use directr::canvas::hex;
use directr::data::{palette_char, sprite, PALETTE_KEYS, SPRITE_NAMES};
use directr::scene::{render, Bg, Item, Project, Scene, Video};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Rect, RichText, Sense, Stroke, StrokeKind, TextureOptions};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PixelTool {
    Pencil,
    Fill,
    Eraser,
}

pub struct CustomizerState {
    pub open: bool,
    pub tool: PixelTool,
    pub brush: char,
    pub mirror_x: bool,
    pub preview_tex: Option<egui::TextureHandle>,
    pub preview_key: u64,
}

impl Default for CustomizerState {
    fn default() -> Self {
        Self {
            open: false,
            tool: PixelTool::Pencil,
            brush: 'c',
            mirror_x: false,
            preview_tex: None,
            preview_key: u64::MAX,
        }
    }
}

fn resolve_char_rgb(it: &Item, ch: char) -> Option<[u8; 3]> {
    if ch == '.' {
        return None;
    }
    if let Some(h) = it.palette.get(&ch.to_string()) {
        return Some(hex(h));
    }
    if ch == 'c' {
        return Some(hex(&it.color));
    }
    palette_char(ch)
}

fn ensure_art(it: &mut Item) -> (usize, usize) {
    if it.art.is_empty() {
        it.art = sprite(&it.sprite)
            .map(|a| a.iter().map(|s| s.to_string()).collect())
            .unwrap_or_else(|| vec!["........".into(); 8]);
    }
    let cols = it.art.iter().map(|r| r.chars().count()).max().unwrap_or(8).max(1);
    for row in &mut it.art {
        let len = row.chars().count();
        if len < cols {
            row.extend(std::iter::repeat_n('.', cols - len));
        }
    }
    (cols, it.art.len())
}

fn set_pixel(art: &mut [String], x: usize, y: usize, ch: char) {
    if let Some(row) = art.get_mut(y) {
        let mut chars: Vec<char> = row.chars().collect();
        if x < chars.len() {
            chars[x] = ch;
            *row = chars.into_iter().collect();
        }
    }
}

fn get_pixel(art: &[String], x: usize, y: usize) -> char {
    art.get(y).and_then(|r| r.chars().nth(x)).unwrap_or('.')
}

fn flood_fill(art: &mut [String], sx: usize, sy: usize, target: char, replacement: char) {
    if target == replacement {
        return;
    }
    let h = art.len();
    let w = art.first().map_or(0, |r| r.chars().count());
    let mut stack = vec![(sx, sy)];
    while let Some((x, y)) = stack.pop() {
        if x >= w || y >= h || get_pixel(art, x, y) != target {
            continue;
        }
        set_pixel(art, x, y, replacement);
        if x > 0 {
            stack.push((x - 1, y));
        }
        if x + 1 < w {
            stack.push((x + 1, y));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
        if y + 1 < h {
            stack.push((x, y + 1));
        }
    }
}

fn resize_art(art: &mut Vec<String>, new_w: usize, new_h: usize) {
    let old = art.clone();
    let mut out = Vec::with_capacity(new_h);
    for y in 0..new_h {
        let mut row = String::with_capacity(new_w);
        for x in 0..new_w {
            row.push(get_pixel(&old, x, y));
        }
        out.push(row);
    }
    *art = out;
}

fn palette_color_row(ui: &mut egui::Ui, label: &str, key: &str, default_hex: &str, it: &mut Item) {
    let cur = it.palette.get(key).cloned().unwrap_or_else(|| default_hex.to_string());
    let mut rgb = hex(&cur);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if egui::color_picker::color_edit_button_srgb(ui, &mut rgb).changed() {
                it.palette.insert(key.to_string(), format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]));
            }
            if it.palette.contains_key(key)
                && ui
                    .add(egui::Button::new(RichText::new("↺").size(11.0).color(MUTED2)).fill(Color32::TRANSPARENT).stroke(Stroke::NONE))
                    .on_hover_text("Reset")
                    .clicked()
            {
                it.palette.remove(key);
            }
        });
    });
}

impl Studio {
    pub fn open_customizer_for_selection(&mut self) {
        if let Sel::Item(i, j) = self.sel {
            if let Some(it) = self.proj.scenes.get(i).and_then(|s| s.item.get(j)) {
                if matches!(it.kind.as_str(), "character" | "sprite") {
                    self.customizer.open = true;
                    return;
                }
            }
        }
        // If no character/sprite selected, select first one in current shot or add a customizable person
        let si = self.cur_scene();
        if let Some(j) = self.proj.scenes[si].item.iter().position(|it| matches!(it.kind.as_str(), "character" | "sprite")) {
            self.select_single(Sel::Item(si, j));
        } else {
            self.add_item(Item {
                kind: "character".into(),
                sprite: "executive".into(),
                at: [0.5, 0.84],
                size: 1.25,
                color: "#1e293b".into(),
                shadow: true,
                catch_light: true,
                ..Item::default()
            });
        }
        self.customizer.open = true;
    }

    pub fn customizer_window(&mut self, ctx: &egui::Context) {
        if !self.customizer.open {
            return;
        }
        let mut open = true;
        let (si, sj) = match self.sel {
            Sel::Item(i, j) if i < self.proj.scenes.len() && j < self.proj.scenes[i].item.len() => (i, j),
            _ => {
                self.customizer.open = false;
                return;
            }
        };

        // Ensure preview texture is fresh
        let key = self.version ^ ((si as u64) << 32) ^ (sj as u64);
        if self.customizer.preview_tex.is_none() || self.customizer.preview_key != key {
            let mut it = self.proj.scenes[si].item[sj].clone();
            it.at = [0.5, if it.kind == "character" { 0.88 } else { 0.62 }];
            it.to = None;
            it.start = 0.0;
            it.end = None;
            it.anim = "none".into();
            it.action = "none".into();
            it.rotation = 0.0;
            it.size = if it.kind == "character" { 3.1 } else { 18.0 };
            let preview_proj = Project {
                video: Video { width: 240, height: 240, fps: 24, style: "blank".into(), ..Video::default() },
                scenes: vec![Scene {
                    duration: 2.0,
                    bg: Some(Bg::Two(["#111218".into(), "#1b1d26".into()])),
                    ground: Some(0.88),
                    ground_color: "#14161e".into(),
                    camera: "static".into(),
                    item: vec![it],
                    ..Scene::default()
                }],
                audio: vec![],
                thumbnail: None,
            };
            let cv = render(&preview_proj, 0.5);
            let img = egui::ColorImage::from_rgb([cv.w, cv.h], &cv.rgb());
            match &mut self.customizer.preview_tex {
                Some(t) => t.set(img, TextureOptions::LINEAR),
                None => self.customizer.preview_tex = Some(ctx.load_texture("customizer_preview", img, TextureOptions::LINEAR)),
            }
            self.customizer.preview_key = key;
        }

        let mut dup_layer = false;
        egui::Window::new("Sprite & Character Customizer")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(770.0)
            .show(ctx, |ui| {
                let it = &mut self.proj.scenes[si].item[sj];
                ui.horizontal_top(|ui| {
                    // Left Column: Live preview + mode switch + presets
                    ui.vertical(|ui| {
                        ui.set_width(248.0);
                        Frame::new().fill(BG0).stroke(Stroke::new(1.0, BORDER)).corner_radius(9.0).inner_margin(8.0).show(ui, |ui| {
                            if let Some(tex) = &self.customizer.preview_tex {
                                let (r, _) = ui.allocate_exact_size(vec2(230.0, 230.0), Sense::hover());
                                ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                            }
                        });
                        ui.add_space(6.0);
                        seg_group(ui, |ui| {
                            if seg_tab(ui, "Character Look", it.kind == "character") {
                                it.kind = "character".into();
                                if !matches!(it.sprite.as_str(), "executive" | "detective" | "presenter" | "silhouette" | "dino_director") {
                                    it.sprite = "executive".into();
                                }
                                it.size = 1.25;
                            }
                            if seg_tab(ui, "Pixel Sprite", it.kind == "sprite") {
                                it.kind = "sprite".into();
                                if sprite(&it.sprite).is_none() {
                                    it.sprite = "person".into();
                                }
                                it.size = 7.0;
                                ensure_art(it);
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new("PRESETS").small().strong().color(MUTED));
                        if it.kind == "character" {
                            ui.horizontal_wrapped(|ui| {
                                for (id, name) in [
                                    ("executive", "Executive"),
                                    ("detective", "Detective"),
                                    ("presenter", "Presenter"),
                                    ("silhouette", "Silhouette"),
                                    ("dino_director", "Dino Director"),
                                ] {
                                    if chip(ui, name, it.sprite == id) {
                                        it.sprite = id.into();
                                    }
                                }
                            });
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                for &name in SPRITE_NAMES {
                                    if chip(ui, name, it.sprite == name) {
                                        it.sprite = name.into();
                                        it.art.clear();
                                        ensure_art(it);
                                    }
                                }
                            });
                        }
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if soft_button(ui, "Duplicate Layer").clicked() {
                                dup_layer = true;
                            }
                            if gold_button(ui, "Done", vec2(90.0, 28.0)).clicked() {
                                self.customizer.open = false;
                            }
                        });
                    });

                    ui.add_space(10.0);

                    // Right Column: Character Wardrobe OR Pixel Sprite Painter
                    ui.vertical(|ui| {
                        ui.set_width(495.0);
                        if it.kind == "character" {
                            character_customizer_ui(ui, it);
                        } else {
                            sprite_painter_ui(ui, it, &mut self.customizer);
                        }
                    });
                });
            });

        if dup_layer {
            self.duplicate_selected();
        }
        self.customizer.open &= open;
    }
}

fn character_customizer_ui(ui: &mut egui::Ui, it: &mut Item) {
    Frame::new().fill(BG2).corner_radius(9.0).inner_margin(12.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("Wardrobe & Features").strong().size(14.0).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if soft_button(ui, "Reset Look").clicked() {
                    it.palette.clear();
                    it.color = "#1e293b".into();
                }
            });
        });

        ui.add_space(6.0);
        ui.label(RichText::new("HAIR STYLE").small().strong().color(MUTED));
        let cur_hair = it.palette.get("hair_style").cloned().unwrap_or_else(|| "short".into());
        ui.horizontal_wrapped(|ui| {
            for (id, lbl) in [("short", "Short"), ("tall", "Tall"), ("spiky", "Spiky"), ("bald", "Bald")] {
                if chip(ui, lbl, cur_hair == id) {
                    it.palette.insert("hair_style".into(), id.into());
                }
            }
        });

        ui.add_space(4.0);
        ui.label(RichText::new("HAT & EYEWEAR").small().strong().color(MUTED));
        let cur_hat = it.palette.get("hat_style").cloned().unwrap_or_else(|| if it.sprite == "detective" { "fedora" } else { "none" }.into());
        let cur_eye = it.palette.get("eyewear").cloned().unwrap_or_else(|| if it.sprite == "dino_director" { "shades" } else { "none" }.into());
        ui.horizontal_wrapped(|ui| {
            for (id, lbl) in [("none", "No Hat"), ("fedora", "Fedora"), ("cap", "Cap"), ("crown", "Crown")] {
                if chip(ui, lbl, cur_hat == id) {
                    it.palette.insert("hat_style".into(), id.into());
                }
            }
            ui.separator();
            for (id, lbl) in [("none", "Plain Eyes"), ("shades", "Shades"), ("glasses", "Glasses")] {
                if chip(ui, lbl, cur_eye == id) {
                    it.palette.insert("eyewear".into(), id.into());
                }
            }
        });

        ui.add_space(6.0);
        ui.label(RichText::new("SKIN TONE").small().strong().color(MUTED));
        ui.horizontal(|ui| {
            let cur_skin = it.palette.get("skin").cloned().unwrap_or_else(|| "#ecc29c".into());
            for tone in ["#fde2cc", "#ecc29c", "#d59b6c", "#b57445", "#8a502b", "#59331d"] {
                let c = hex(tone);
                let (r, resp) = ui.allocate_exact_size(vec2(24.0, 20.0), Sense::click());
                ui.painter().rect_filled(r, 4.0, Color32::from_rgb(c[0], c[1], c[2]));
                if cur_skin.eq_ignore_ascii_case(tone) {
                    ui.painter().rect_stroke(r, 4.0, Stroke::new(1.5, ACCENT), StrokeKind::Outside);
                }
                if resp.clicked() {
                    it.palette.insert("skin".into(), tone.into());
                }
            }
        });

        ui.add_space(6.0);
        ui.columns(2, |cols| {
            cols[0].horizontal(|ui| {
                ui.label(RichText::new("Suit / Body").size(12.0).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut c = hex(&it.color);
                    if egui::color_picker::color_edit_button_srgb(ui, &mut c).changed() {
                        it.color = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                    }
                });
            });
            palette_color_row(&mut cols[0], "Shirt", "shirt", "#eef0f5", it);
            palette_color_row(&mut cols[0], "Tie / Accent", "tie", "#dc2626", it);
            palette_color_row(&mut cols[0], "Skin (Custom)", "skin", "#ecc29c", it);

            palette_color_row(&mut cols[1], "Hair", "hair", "#241c18", it);
            palette_color_row(&mut cols[1], "Trousers", "pants", "#141824", it);
            palette_color_row(&mut cols[1], "Hat", "hat", "#18181c", it);
            palette_color_row(&mut cols[1], "Shoes", "shoes", "#121216", it);
        });

        ui.add_space(6.0);
        let mut hsc = it.palette.get("head_scale").and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
        if slider_reset(ui, "Head size", &mut hsc, 0.70..=1.50, 1.0, "×", 2) {
            it.palette.insert("head_scale".into(), format!("{hsc:.2}"));
        }
        let mut bw = it.palette.get("body_width").and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
        if slider_reset(ui, "Shoulder width", &mut bw, 0.75..=1.45, 1.0, "×", 2) {
            it.palette.insert("body_width".into(), format!("{bw:.2}"));
        }
    });
}

fn sprite_painter_ui(ui: &mut egui::Ui, it: &mut Item, st: &mut CustomizerState) {
    let (cols, rows) = ensure_art(it);
    Frame::new().fill(BG2).corner_radius(9.0).inner_margin(12.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Tools row
        ui.horizontal_wrapped(|ui| {
            for (t, lbl) in [(PixelTool::Pencil, "Pencil"), (PixelTool::Fill, "Fill"), (PixelTool::Eraser, "Eraser")] {
                if chip(ui, lbl, st.tool == t) {
                    st.tool = t;
                }
            }
            pro_checkbox(ui, &mut st.mirror_x, "Mirror X");
            if soft_button(ui, "Flip H").clicked() {
                for row in &mut it.art {
                    *row = row.chars().rev().collect();
                }
            }
            if soft_button(ui, "Clear").clicked() {
                it.art = vec![".".repeat(cols); rows];
            }
            if soft_button(ui, "Reset").clicked() {
                it.art.clear();
                ensure_art(it);
            }
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("GRID").small().strong().color(MUTED));
            for (gw, gh, lbl) in [(8, 8, "8×8"), (12, 14, "12×14"), (16, 16, "16×16")] {
                if chip(ui, lbl, cols == gw && rows == gh) {
                    resize_art(&mut it.art, gw, gh);
                }
            }
        });

        ui.add_space(8.0);
        // Interactive Pixel Canvas
        let (cols, rows) = ensure_art(it);
        let max_box = 252.0f32;
        let cell = (max_box / cols.max(rows) as f32).floor().max(10.0);
        let grid_sz = vec2(cols as f32 * cell, rows as f32 * cell);
        let (rect, resp) = ui.allocate_exact_size(grid_sz, Sense::click_and_drag());
        let p = ui.painter();
        p.rect_filled(rect, 4.0, BG0);

        for y in 0..rows {
            for x in 0..cols {
                let ch = get_pixel(&it.art, x, y);
                let cr = Rect::from_min_size(pos2(rect.left() + x as f32 * cell, rect.top() + y as f32 * cell), vec2(cell, cell));
                let bg = if (x + y) % 2 == 0 { Color32::from_rgb(16, 16, 22) } else { Color32::from_rgb(22, 22, 30) };
                p.rect_filled(cr, 0.0, bg);
                if let Some(rgb) = resolve_char_rgb(it, ch) {
                    p.rect_filled(cr.shrink(0.5), 1.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                }
                p.rect_stroke(cr, 0.0, Stroke::new(0.5, Color32::from_rgb(32, 32, 42)), StrokeKind::Inside);
            }
        }

        // Paint / Erase pointer handling
        let primary_down = ui.input(|i| i.pointer.primary_down());
        let secondary_down = ui.input(|i| i.pointer.secondary_down());
        if let Some(pos) = resp.interact_pointer_pos().or_else(|| if primary_down || secondary_down { resp.hover_pos() } else { None }) {
            if rect.contains(pos) {
                let gx = ((pos.x - rect.left()) / cell).floor() as usize;
                let gy = ((pos.y - rect.top()) / cell).floor() as usize;
                if gx < cols && gy < rows {
                    let cr = Rect::from_min_size(pos2(rect.left() + gx as f32 * cell, rect.top() + gy as f32 * cell), vec2(cell, cell));
                    p.rect_stroke(cr, 0.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);

                    if secondary_down {
                        set_pixel(&mut it.art, gx, gy, '.');
                        if st.mirror_x {
                            set_pixel(&mut it.art, cols - 1 - gx, gy, '.');
                        }
                    } else if primary_down {
                        let draw_ch = if st.tool == PixelTool::Eraser { '.' } else { st.brush };
                        if st.tool == PixelTool::Fill {
                            let target = get_pixel(&it.art, gx, gy);
                            flood_fill(&mut it.art, gx, gy, target, draw_ch);
                        } else {
                            set_pixel(&mut it.art, gx, gy, draw_ch);
                            if st.mirror_x {
                                set_pixel(&mut it.art, cols - 1 - gx, gy, draw_ch);
                            }
                        }
                    }
                }
            }
        }

        ui.add_space(8.0);
        ui.label(RichText::new("PALETTE  (left-click paints, right-click erases; edit any swatch color)").small().strong().color(MUTED));
        ui.horizontal_wrapped(|ui| {
            for &(ch, name) in PALETTE_KEYS {
                let rgb = resolve_char_rgb(it, ch).unwrap_or([255, 255, 255]);
                let active = st.brush == ch && st.tool != PixelTool::Eraser;
                let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                p_swatch(ui.painter(), r, Color32::from_rgb(rgb[0], rgb[1], rgb[2]), ch, active);
                if resp.on_hover_text(name).clicked() {
                    st.brush = ch;
                    if st.tool == PixelTool::Eraser {
                        st.tool = PixelTool::Pencil;
                    }
                }
            }
        });

        // Customize active swatch RGB directly
        if st.brush != '.' {
            let key = st.brush.to_string();
            let cur = resolve_char_rgb(it, st.brush).unwrap_or([255, 255, 255]);
            let mut rgb = cur;
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let label = PALETTE_KEYS.iter().find(|(c, _)| *c == st.brush).map_or("Brush", |(_, n)| *n);
                ui.label(RichText::new(format!("Customize '{0}' ({label}) color:", st.brush)).size(12.0).color(TEXT));
                if egui::color_picker::color_edit_button_srgb(ui, &mut rgb).changed() {
                    let h = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                    if st.brush == 'c' && !it.palette.contains_key("c") {
                        it.color = h;
                    } else {
                        it.palette.insert(key, h);
                    }
                }
            });
        }
    });
}

fn p_swatch(p: &egui::Painter, r: Rect, col: Color32, ch: char, active: bool) {
    p.rect_filled(r, 5.0, col);
    if active {
        p.rect_stroke(r, 5.0, Stroke::new(2.0, ACCENT), StrokeKind::Outside);
    }
    let lum = (col.r() as f32 * 0.299 + col.g() as f32 * 0.587 + col.b() as f32 * 0.114) > 135.0;
    p.text(r.center(), Align2::CENTER_CENTER, ch.to_string(), FontId::monospace(11.0), if lum { Color32::BLACK } else { Color32::WHITE });
}
