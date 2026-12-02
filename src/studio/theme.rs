//! Professional dark studio theme: native Segoe UI / Inter typography, clean surface elevation, segmented tabs & custom sliders.
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Rect, Response, Sense, Stroke, TextStyle};

pub const BG0: Color32 = Color32::from_rgb(8, 8, 11);         // #08080b deepest surround
pub const BG_STAGE: Color32 = Color32::from_rgb(11, 11, 15);   // #0b0b0f stage
pub const BG1: Color32 = Color32::from_rgb(17, 17, 22);        // #111116 panels
pub const BG2: Color32 = Color32::from_rgb(25, 25, 32);        // #191920 cards/controls
pub const BG3: Color32 = Color32::from_rgb(36, 36, 46);        // #24242e hover/elevated

// Opaque surface-stepped slate hairlines (never invalid premultiplied white!)
pub const BORDER: Color32 = Color32::from_rgb(30, 30, 38);     // #1e1e26 subtle divider
pub const BORDER_HI: Color32 = Color32::from_rgb(46, 46, 58);  // #2e2e3a elevated edge

pub const TEXT: Color32 = Color32::from_rgb(242, 241, 236);
pub const MUTED: Color32 = Color32::from_rgb(154, 152, 145);
pub const MUTED2: Color32 = Color32::from_rgb(104, 102, 98);

pub const ACCENT: Color32 = Color32::from_rgb(251, 191, 36);   // #fbbf24 amber gold
pub const ORANGE: Color32 = Color32::from_rgb(249, 115, 22);   // #f97316
pub const BLUE_CHECK: Color32 = Color32::from_rgb(59, 130, 246);
pub const GOLD_TEXT: Color32 = Color32::from_rgb(255, 220, 128);
pub const GOLD_FILL: Color32 = Color32::from_rgb(42, 33, 15);
pub const GOLD_HOVER: Color32 = Color32::from_rgb(253, 211, 90);

pub const SCENE_COL: Color32 = Color32::from_rgb(26, 26, 34);
pub const AUDIO_CLIP: Color32 = Color32::from_rgb(39, 78, 80);
pub const AUDIO_WAVE: Color32 = Color32::from_rgb(148, 210, 206);
pub const AUDIO_LABEL: Color32 = Color32::from_rgb(230, 251, 248);
pub const PLAYHEAD: Color32 = Color32::from_rgb(251, 191, 36);

pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
pub const DANGER_FILL: Color32 = Color32::from_rgb(38, 18, 20);
pub const DANGER_TEXT: Color32 = Color32::from_rgb(252, 165, 165);

pub fn item_color(kind: &str) -> Color32 {
    match kind {
        "text" => Color32::from_rgb(148, 82, 34),
        "character" | "sprite" => Color32::from_rgb(98, 62, 144),
        "image" => Color32::from_rgb(40, 98, 118),
        "pie_chart" | "bar_chart" | "magnifying_glass" => Color32::from_rgb(160, 110, 32),
        "line" | "arrow" => Color32::from_rgb(140, 50, 80),
        _ => Color32::from_rgb(64, 70, 94),
    }
}

fn load_ui_font_bytes() -> Option<Vec<u8>> {
    for path in [
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            return Some(bytes);
        }
    }
    None
}

pub fn apply(ctx: &egui::Context) {
    if let Some(bytes) = load_ui_font_bytes() {
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert("pro_ui".to_owned(), FontData::from_owned(bytes).into());
        if let Some(vec) = fonts.families.get_mut(&FontFamily::Proportional) {
            vec.insert(0, "pro_ui".to_owned());
        }
        ctx.set_fonts(fonts);
    }

    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = BG1;
        v.window_fill = BG1;
        v.extreme_bg_color = BG0;
        v.faint_bg_color = BG2;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = GOLD_FILL;
        v.selection.stroke = Stroke::NONE;
        v.hyperlink_color = ACCENT;
        v.window_stroke = Stroke::new(1.0, BORDER_HI);
        v.window_corner_radius = CornerRadius::same(10);

        let r = CornerRadius::same(6);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = r;
            w.expansion = 0.0;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);

        v.widgets.inactive.bg_fill = BG2;
        v.widgets.inactive.weak_bg_fill = BG2;
        v.widgets.inactive.bg_stroke = Stroke::NONE;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);

        v.widgets.hovered.bg_fill = BG3;
        v.widgets.hovered.weak_bg_fill = BG3;
        v.widgets.hovered.bg_stroke = Stroke::NONE;
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);

        v.widgets.active.bg_fill = Color32::from_rgb(46, 46, 58);
        v.widgets.active.weak_bg_fill = Color32::from_rgb(46, 46, 58);
        v.widgets.active.bg_stroke = Stroke::NONE;
        v.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);

        v.widgets.open.bg_fill = BG3;
        v.widgets.open.weak_bg_fill = BG3;
        v.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_HI);

        s.spacing.item_spacing = egui::vec2(6.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.slider_width = 140.0;
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(15.5));
        s.text_styles.insert(TextStyle::Body, FontId::proportional(13.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(12.5));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
    });
}

/// Clean borderless dark button (flat elevated surface, no white wireframes).
pub fn soft_button(ui: &mut egui::Ui, label: &str) -> Response {
    let b = egui::Button::new(egui::RichText::new(label).size(12.0).color(TEXT))
        .fill(BG2)
        .stroke(Stroke::NONE)
        .corner_radius(6.0);
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Selectable pill button: ghost/elevated when inactive, soft amber pill when active.
pub fn chip(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let (fill, stroke, txt) = if active {
        (GOLD_FILL, Stroke::new(1.0, Color32::from_rgb(190, 142, 30)), GOLD_TEXT)
    } else {
        (BG2, Stroke::NONE, MUTED)
    };
    let b = egui::Button::new(egui::RichText::new(label).size(12.0).color(txt))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(6.0);
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Segmented tab inside a recessed pill group (zero harsh border when inactive).
pub fn seg_tab(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let (fill, stroke, txt) = if active {
        (GOLD_FILL, Stroke::new(1.0, Color32::from_rgb(176, 132, 28)), GOLD_TEXT)
    } else {
        (Color32::TRANSPARENT, Stroke::NONE, MUTED)
    };
    let b = egui::Button::new(egui::RichText::new(label).size(12.0).color(txt))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(6.0);
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Recessed dark container for segmented tab groups.
pub fn seg_group(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(BG0)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                add_contents(ui);
            });
        });
}

/// Primary gold CTA button (Export, + Shot).
pub fn gold_button(ui: &mut egui::Ui, label: &str, min_size: egui::Vec2) -> Response {
    let b = egui::Button::new(egui::RichText::new(label).strong().size(12.5).color(BG0))
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(7.0)
        .min_size(min_size);
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Clean rounded checkbox matching Dinoctor's filled blue check style (no harsh egui border).
pub fn pro_checkbox(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::click());
        let p = ui.painter();
        if *checked {
            p.rect_filled(rect, 4.0, BLUE_CHECK);
            let c = rect.center();
            p.line_segment([c + vec2(-3.5, 0.2), c + vec2(-1.0, 2.8)], Stroke::new(1.7, Color32::WHITE));
            p.line_segment([c + vec2(-1.0, 2.8), c + vec2(3.8, -2.8)], Stroke::new(1.7, Color32::WHITE));
        } else {
            p.rect_filled(rect, 4.0, BG3);
        }
        let lresp = ui.add(egui::Label::new(egui::RichText::new(label).size(12.0).color(if *checked { TEXT } else { MUTED })).sense(Sense::click()));
        if resp.clicked() || lresp.clicked() {
            *checked = !*checked;
            changed = true;
        }
        if resp.hovered() || lresp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    });
    changed
}

/// Custom pro-NLE horizontal slider with filled amber bar + clean thumb + `↺` reset button.
pub fn slider_reset(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    default: f32,
    suffix: &str,
    decimals: usize,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new(egui::RichText::new("↺").size(11.0).color(MUTED2)).fill(Color32::TRANSPARENT).stroke(Stroke::NONE))
                .on_hover_text("Reset")
                .clicked()
            {
                *val = default;
                changed = true;
            }
            let fmt = match decimals {
                0 => format!("{:.0}{suffix}", *val),
                2 => format!("{:.2}{suffix}", *val),
                _ => format!("{:.1}{suffix}", *val),
            };
            ui.label(egui::RichText::new(fmt).monospace().size(11.5).color(TEXT));
        });
    });

    let (min_v, max_v) = (*range.start(), *range.end());
    let span = (max_v - min_v).max(1e-6);
    let w = ui.available_width().max(40.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 16.0), Sense::click_and_drag());
    let pad = 6.0;
    let track_l = rect.left() + pad;
    let track_r = (rect.right() - pad).max(track_l + 1.0);
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let f = ((pos.x - track_l) / (track_r - track_l)).clamp(0.0, 1.0);
            *val = min_v + f * span;
            changed = true;
        }
    }
    let f = ((*val - min_v) / span).clamp(0.0, 1.0);
    let kx = track_l + f * (track_r - track_l);
    let cy = rect.center().y;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(pos2(track_l, cy - 2.0), pos2(track_r, cy + 2.0)), 2.0, Color32::from_rgb(42, 42, 52));
    p.rect_filled(Rect::from_min_max(pos2(track_l, cy - 2.0), pos2(kx, cy + 2.0)), 2.0, ACCENT);
    let thumb_r = if resp.hovered() || resp.dragged() { 6.0 } else { 5.0 };
    p.circle_filled(pos2(kx, cy), thumb_r + 1.5, BG1);
    p.circle_filled(pos2(kx, cy), thumb_r, if resp.hovered() || resp.dragged() { GOLD_HOVER } else { TEXT });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    changed
}

/// Paint the signature Dinoctor pixel dinosaur badge in the top-left corner.
pub fn draw_dino_badge(ui: &mut egui::Ui, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let p = ui.painter();
    let c = rect.center();
    p.circle_filled(c, size * 0.48, Color32::from_rgb(38, 28, 12));
    p.circle_stroke(c, size * 0.48, Stroke::new(1.3, Color32::from_rgb(190, 142, 30)));
    let u = size * 0.085;
    let px = |gx: f32, gy: f32, gw: f32, gh: f32, col: Color32| {
        p.rect_filled(Rect::from_min_size(pos2(c.x + gx * u, c.y + gy * u), vec2(gw * u, gh * u)), 0.5, col);
    };
    px(-2.0, -3.0, 4.5, 3.0, ACCENT);
    px(0.0, -2.2, 2.8, 1.0, BG0);
    px(-2.5, 0.0, 3.5, 3.2, ACCENT);
    px(-4.0, 1.5, 1.8, 1.4, ORANGE);
    px(1.2, 0.4, 2.2, 1.8, TEXT);
    px(1.2, 0.2, 2.2, 0.6, BG0);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Subtle architectural grid behind the center preview stage.
pub fn paint_stage_grid(painter: &egui::Painter, rect: Rect) {
    let step = 44.0;
    let col = Color32::from_rgb(20, 20, 26);
    let mut x = (rect.left() / step).floor() * step;
    while x < rect.right() {
        if x >= rect.left() {
            painter.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], Stroke::new(1.0, col));
        }
        x += step;
    }
    let mut y = (rect.top() / step).floor() * step;
    while y < rect.bottom() {
        if y >= rect.top() {
            painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(1.0, col));
        }
        y += step;
    }
}

#[derive(Clone, Copy)]
pub enum Icon {
    First,
    PrevShot,
    StepBack,
    Play,
    Pause,
    StepFwd,
    NextShot,
    Last,
}

pub fn icon_button(ui: &mut egui::Ui, icon: Icon, primary: bool) -> Response {
    let size = if primary { vec2(32.0, 32.0) } else { vec2(26.0, 26.0) };
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let c = rect.center();

    if primary {
        let bg = if resp.hovered() { GOLD_HOVER } else { ACCENT };
        p.circle_filled(c, 15.0, bg);
        let fg = BG0;
        match icon {
            Icon::Play => {
                let tri = vec![pos2(c.x - 3.8, c.y - 6.0), pos2(c.x - 3.8, c.y + 6.0), pos2(c.x + 6.5, c.y)];
                p.add(egui::Shape::convex_polygon(tri, fg, Stroke::NONE));
            }
            Icon::Pause => {
                for dx in [-3.0, 3.0] {
                    p.rect_filled(Rect::from_center_size(pos2(c.x + dx, c.y), vec2(3.0, 11.0)), 1.0, fg);
                }
            }
            _ => {}
        }
    } else {
        if resp.hovered() {
            p.rect_filled(rect, 5.0, BG3);
        }
        let fg = if resp.hovered() { TEXT } else { MUTED };
        let r = 4.4;
        let tri = |dir: f32, x: f32| {
            vec![pos2(c.x + x - dir * r * 0.6, c.y - r), pos2(c.x + x - dir * r * 0.6, c.y + r), pos2(c.x + x + dir * r * 0.85, c.y)]
        };
        match icon {
            Icon::First => {
                p.rect_filled(Rect::from_center_size(pos2(c.x - 4.2, c.y), vec2(1.8, 9.0)), 0.5, fg);
                p.add(egui::Shape::convex_polygon(tri(-1.0, 1.5), fg, Stroke::NONE));
            }
            Icon::PrevShot => {
                p.add(egui::Shape::convex_polygon(tri(-1.0, -2.0), fg, Stroke::NONE));
                p.add(egui::Shape::convex_polygon(tri(-1.0, 3.0), fg, Stroke::NONE));
            }
            Icon::StepBack => {
                p.add(egui::Shape::convex_polygon(tri(-1.0, 0.5), fg, Stroke::NONE));
            }
            Icon::StepFwd => {
                p.add(egui::Shape::convex_polygon(tri(1.0, -0.5), fg, Stroke::NONE));
            }
            Icon::NextShot => {
                p.add(egui::Shape::convex_polygon(tri(1.0, -3.0), fg, Stroke::NONE));
                p.add(egui::Shape::convex_polygon(tri(1.0, 2.0), fg, Stroke::NONE));
            }
            Icon::Last => {
                p.add(egui::Shape::convex_polygon(tri(1.0, -1.5), fg, Stroke::NONE));
                p.rect_filled(Rect::from_center_size(pos2(c.x + 4.2, c.y), vec2(1.8, 9.0)), 0.5, fg);
            }
            _ => {}
        }
    }
    let _ = Align2::CENTER_CENTER;
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
