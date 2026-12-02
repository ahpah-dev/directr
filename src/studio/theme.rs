//! Look and feel: dark editor palette with a single accent.
use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle};

pub const ACCENT: Color32 = Color32::from_rgb(37, 230, 214);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(20, 120, 115);
pub const BG0: Color32 = Color32::from_rgb(14, 14, 18); // deepest: timeline, preview surround
pub const BG1: Color32 = Color32::from_rgb(22, 22, 28); // panels
pub const BG2: Color32 = Color32::from_rgb(34, 34, 42); // raised: buttons, inputs
pub const BG3: Color32 = Color32::from_rgb(48, 48, 60); // hover
pub const TEXT: Color32 = Color32::from_rgb(226, 228, 235);
pub const MUTED: Color32 = Color32::from_rgb(130, 134, 150);
pub const SCENE_COL: Color32 = Color32::from_rgb(56, 98, 170);
pub const AUDIO_COL: Color32 = Color32::from_rgb(52, 140, 96);
pub const PLAYHEAD: Color32 = Color32::from_rgb(255, 82, 96);

pub fn item_color(kind: &str) -> Color32 {
    match kind {
        "text" => Color32::from_rgb(176, 112, 52),
        "sprite" => Color32::from_rgb(150, 84, 170),
        "image" => Color32::from_rgb(52, 132, 150),
        "line" => Color32::from_rgb(170, 70, 100),
        _ => Color32::from_rgb(110, 110, 140),
    }
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = BG1;
        v.window_fill = BG1;
        v.extreme_bg_color = BG0;
        v.faint_bg_color = BG2;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.hyperlink_color = ACCENT;
        v.window_stroke = Stroke::new(1.0, BG3);
        v.window_corner_radius = CornerRadius::same(10);
        let r = CornerRadius::same(6);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = r;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BG2);
        v.widgets.inactive.bg_fill = BG2;
        v.widgets.inactive.weak_bg_fill = BG2;
        v.widgets.hovered.bg_fill = BG3;
        v.widgets.hovered.weak_bg_fill = BG3;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_DIM);
        v.widgets.active.bg_fill = ACCENT_DIM;
        v.widgets.active.weak_bg_fill = ACCENT_DIM;
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.slider_width = 150.0;
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(17.0));
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
    });
}

#[derive(Clone, Copy)]
pub enum Icon {
    Play,
    Pause,
    Prev,
    Next,
}

/// Painted transport icon (no emoji font dependency). `primary` fills it with the accent.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, primary: bool) -> egui::Response {
    let size = if primary { egui::vec2(48.0, 30.0) } else { egui::vec2(34.0, 30.0) };
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let (bg, fg) = match (primary, resp.hovered()) {
        (true, true) => (Color32::from_rgb(90, 245, 230), Color32::BLACK),
        (true, false) => (ACCENT, Color32::BLACK),
        (false, true) => (BG3, TEXT),
        (false, false) => (BG2, TEXT),
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(7), bg);
    let c = rect.center();
    let r = 6.0;
    let tri = |dir: f32, x: f32| {
        vec![egui::pos2(c.x + x - dir * r * 0.6, c.y - r), egui::pos2(c.x + x - dir * r * 0.6, c.y + r), egui::pos2(c.x + x + dir * r * 0.9, c.y)]
    };
    match icon {
        Icon::Play => {
            p.add(egui::Shape::convex_polygon(tri(1.0, 1.0), fg, Stroke::NONE));
        }
        Icon::Pause => {
            for dx in [-3.5, 3.5] {
                p.rect_filled(egui::Rect::from_center_size(egui::pos2(c.x + dx, c.y), egui::vec2(3.5, 12.0)), 1.0, fg);
            }
        }
        Icon::Prev => {
            p.add(egui::Shape::convex_polygon(tri(-1.0, 2.0), fg, Stroke::NONE));
            p.rect_filled(egui::Rect::from_center_size(egui::pos2(c.x - 5.5, c.y), egui::vec2(2.5, 12.0)), 1.0, fg);
        }
        Icon::Next => {
            p.add(egui::Shape::convex_polygon(tri(1.0, -2.0), fg, Stroke::NONE));
            p.rect_filled(egui::Rect::from_center_size(egui::pos2(c.x + 5.5, c.y), egui::vec2(2.5, 12.0)), 1.0, fg);
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
