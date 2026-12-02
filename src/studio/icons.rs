//! Crisp monochrome vector icons painted directly with egui::Painter (zero OS emoji dependencies).
use eframe::egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy)]
pub enum VecIcon {
    Style,
    Media,
    Samples,
    Backdrop,
    People,
    Objects,
    Learn,
    Effects,
    Camera,
    Light,
    Path,
    Action,
    Voice,
    Text,
    Split,
    Duplicate,
    Trash,
    Keyframe,
    Undo,
    Redo,
    SoundOn,
    SoundOff,
    Agent,
}

pub fn paint(p: &Painter, c: Pos2, size: f32, icon: VecIcon, col: Color32) {
    let s = size * 0.5;
    let st = Stroke::new(1.45, col);
    let thin = Stroke::new(1.2, col);
    match icon {
        VecIcon::Style => {
            // 4-point sparkle + small dot
            let pts = vec![
                pos2(c.x, c.y - s),
                pos2(c.x + s * 0.28, c.y - s * 0.28),
                pos2(c.x + s, c.y),
                pos2(c.x + s * 0.28, c.y + s * 0.28),
                pos2(c.x, c.y + s),
                pos2(c.x - s * 0.28, c.y + s * 0.28),
                pos2(c.x - s, c.y),
                pos2(c.x - s * 0.28, c.y - s * 0.28),
            ];
            p.add(Shape::closed_line(pts, st));
        }
        VecIcon::Media => {
            let r = Rect::from_center_size(c, vec2(s * 1.9, s * 1.45));
            p.rect_stroke(r, 2.5, st, StrokeKind::Middle);
            p.circle_filled(pos2(c.x - s * 0.42, c.y - s * 0.22), s * 0.18, col);
            let mtn = vec![
                pos2(r.left() + 2.0, r.bottom() - 2.0),
                pos2(c.x - s * 0.1, c.y + s * 0.05),
                pos2(c.x + s * 0.2, c.y + s * 0.35),
                pos2(c.x + s * 0.55, c.y - s * 0.05),
                pos2(r.right() - 2.0, r.bottom() - 2.0),
            ];
            p.add(Shape::line(mtn, thin));
        }
        VecIcon::Samples => {
            let d = s * 0.48;
            let sz = vec2(s * 0.72, s * 0.72);
            for (dx, dy) in [(-d, -d), (d, -d), (-d, d), (d, d)] {
                p.rect_stroke(Rect::from_center_size(pos2(c.x + dx, c.y + dy), sz), 2.0, st, StrokeKind::Middle);
            }
        }
        VecIcon::Backdrop => {
            let r = Rect::from_center_size(c, vec2(s * 1.9, s * 1.45));
            p.rect_stroke(r, 2.5, st, StrokeKind::Middle);
            p.line_segment([pos2(r.left() + 2.0, c.y + s * 0.22), pos2(r.right() - 2.0, c.y + s * 0.22)], thin);
            p.circle_stroke(pos2(c.x + s * 0.35, c.y - s * 0.22), s * 0.22, thin);
        }
        VecIcon::People => {
            p.circle_stroke(pos2(c.x, c.y - s * 0.42), s * 0.36, st);
            let arc = vec![
                pos2(c.x - s * 0.72, c.y + s * 0.85),
                pos2(c.x - s * 0.52, c.y + s * 0.22),
                pos2(c.x + s * 0.52, c.y + s * 0.22),
                pos2(c.x + s * 0.72, c.y + s * 0.85),
            ];
            p.add(Shape::line(arc, st));
        }
        VecIcon::Objects => {
            // Isometric cube
            let top = vec![
                pos2(c.x, c.y - s * 0.9),
                pos2(c.x + s * 0.8, c.y - s * 0.42),
                pos2(c.x, c.y + s * 0.05),
                pos2(c.x - s * 0.8, c.y - s * 0.42),
            ];
            p.add(Shape::closed_line(top, st));
            p.line_segment([pos2(c.x - s * 0.8, c.y - s * 0.42), pos2(c.x - s * 0.8, c.y + s * 0.48)], st);
            p.line_segment([pos2(c.x + s * 0.8, c.y - s * 0.42), pos2(c.x + s * 0.8, c.y + s * 0.48)], st);
            p.line_segment([pos2(c.x, c.y + s * 0.05), pos2(c.x, c.y + s * 0.92)], st);
            p.line_segment([pos2(c.x - s * 0.8, c.y + s * 0.48), pos2(c.x, c.y + s * 0.92)], st);
            p.line_segment([pos2(c.x + s * 0.8, c.y + s * 0.48), pos2(c.x, c.y + s * 0.92)], st);
        }
        VecIcon::Learn => {
            let r = Rect::from_center_size(c, vec2(s * 1.7, s * 1.35));
            p.rect_stroke(r, 2.0, st, StrokeKind::Middle);
            p.line_segment([pos2(c.x, r.top()), pos2(c.x, r.bottom())], thin);
            p.line_segment([pos2(r.left() + 3.0, c.y - s * 0.25), pos2(c.x - 2.0, c.y - s * 0.25)], thin);
            p.line_segment([pos2(c.x + 2.0, c.y - s * 0.25), pos2(r.right() - 3.0, c.y - s * 0.25)], thin);
        }
        VecIcon::Effects => {
            // Diagonal magic wand + spark
            p.line_segment([pos2(c.x - s * 0.75, c.y + s * 0.75), pos2(c.x + s * 0.35, c.y - s * 0.35)], st);
            let sp = pos2(c.x + s * 0.45, c.y - s * 0.45);
            p.line_segment([sp - vec2(s * 0.38, 0.0), sp + vec2(s * 0.38, 0.0)], thin);
            p.line_segment([sp - vec2(0.0, s * 0.38), sp + vec2(0.0, s * 0.38)], thin);
        }
        VecIcon::Camera => {
            let body = Rect::from_center_size(pos2(c.x - s * 0.18, c.y), vec2(s * 1.25, s * 1.15));
            p.rect_stroke(body, 2.5, st, StrokeKind::Middle);
            let lens = vec![
                pos2(body.right(), c.y - s * 0.25),
                pos2(c.x + s * 0.92, c.y - s * 0.52),
                pos2(c.x + s * 0.92, c.y + s * 0.52),
                pos2(body.right(), c.y + s * 0.25),
            ];
            p.add(Shape::closed_line(lens, st));
        }
        VecIcon::Light => {
            p.circle_stroke(c, s * 0.42, st);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                p.line_segment([c + vec2(a.cos(), a.sin()) * (s * 0.62), c + vec2(a.cos(), a.sin()) * (s * 0.92)], thin);
            }
        }
        VecIcon::Path => {
            let pts = vec![
                pos2(c.x - s * 0.75, c.y + s * 0.55),
                pos2(c.x - s * 0.15, c.y - s * 0.55),
                pos2(c.x + s * 0.25, c.y + s * 0.35),
                pos2(c.x + s * 0.75, c.y - s * 0.45),
            ];
            p.add(Shape::line(pts, st));
            p.circle_filled(pos2(c.x - s * 0.75, c.y + s * 0.55), 2.1, col);
            p.circle_filled(pos2(c.x + s * 0.75, c.y - s * 0.45), 2.1, col);
        }
        VecIcon::Action => {
            // Lightning bolt
            let bolt = vec![
                pos2(c.x + s * 0.15, c.y - s * 0.92),
                pos2(c.x - s * 0.55, c.y + s * 0.08),
                pos2(c.x + s * 0.05, c.y + s * 0.08),
                pos2(c.x - s * 0.15, c.y + s * 0.92),
                pos2(c.x + s * 0.55, c.y - s * 0.08),
                pos2(c.x - s * 0.05, c.y - s * 0.08),
            ];
            p.add(Shape::closed_line(bolt, st));
        }
        VecIcon::Voice => {
            p.rect_stroke(Rect::from_center_size(pos2(c.x, c.y - s * 0.22), vec2(s * 0.62, s * 0.95)), 4.0, st, StrokeKind::Middle);
            let cup = vec![
                pos2(c.x - s * 0.62, c.y - s * 0.10),
                pos2(c.x - s * 0.45, c.y + s * 0.42),
                pos2(c.x + s * 0.45, c.y + s * 0.42),
                pos2(c.x + s * 0.62, c.y - s * 0.10),
            ];
            p.add(Shape::line(cup, thin));
            p.line_segment([pos2(c.x, c.y + s * 0.42), pos2(c.x, c.y + s * 0.86)], st);
            p.line_segment([pos2(c.x - s * 0.4, c.y + s * 0.86), pos2(c.x + s * 0.4, c.y + s * 0.86)], st);
        }
        VecIcon::Text => {
            p.line_segment([pos2(c.x - s * 0.68, c.y - s * 0.68), pos2(c.x + s * 0.68, c.y - s * 0.68)], Stroke::new(1.8, col));
            p.line_segment([pos2(c.x, c.y - s * 0.68), pos2(c.x, c.y + s * 0.72)], Stroke::new(1.8, col));
            p.line_segment([pos2(c.x - s * 0.28, c.y + s * 0.72), pos2(c.x + s * 0.28, c.y + s * 0.72)], thin);
        }
        VecIcon::Split => {
            p.line_segment([pos2(c.x - s * 0.65, c.y - s * 0.65), pos2(c.x + s * 0.65, c.y + s * 0.65)], st);
            p.line_segment([pos2(c.x - s * 0.65, c.y + s * 0.65), pos2(c.x + s * 0.65, c.y - s * 0.65)], st);
            p.circle_stroke(pos2(c.x - s * 0.58, c.y + s * 0.58), s * 0.26, thin);
            p.circle_stroke(pos2(c.x - s * 0.58, c.y - s * 0.58), s * 0.26, thin);
        }
        VecIcon::Duplicate => {
            p.rect_stroke(Rect::from_center_size(pos2(c.x - s * 0.2, c.y - s * 0.2), vec2(s * 1.0, s * 1.0)), 1.5, st, StrokeKind::Middle);
            p.rect_stroke(Rect::from_center_size(pos2(c.x + s * 0.25, c.y + s * 0.25), vec2(s * 1.0, s * 1.0)), 1.5, st, StrokeKind::Middle);
        }
        VecIcon::Trash => {
            p.line_segment([pos2(c.x - s * 0.7, c.y - s * 0.52), pos2(c.x + s * 0.7, c.y - s * 0.52)], st);
            p.line_segment([pos2(c.x - s * 0.25, c.y - s * 0.78), pos2(c.x + s * 0.25, c.y - s * 0.78)], st);
            p.rect_stroke(Rect::from_min_max(pos2(c.x - s * 0.52, c.y - s * 0.50), pos2(c.x + s * 0.52, c.y + s * 0.78)), 1.5, st, StrokeKind::Middle);
        }
        VecIcon::Keyframe => {
            let pts = vec![
                pos2(c.x, c.y - s * 0.8),
                pos2(c.x + s * 0.8, c.y),
                pos2(c.x, c.y + s * 0.8),
                pos2(c.x - s * 0.8, c.y),
            ];
            p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
        }
        VecIcon::Undo | VecIcon::Redo => {
            let dir = if matches!(icon, VecIcon::Undo) { 1.0 } else { -1.0 };
            let pts = vec![
                pos2(c.x + dir * s * 0.65, c.y + s * 0.45),
                pos2(c.x + dir * s * 0.65, c.y - s * 0.15),
                pos2(c.x - dir * s * 0.55, c.y - s * 0.15),
            ];
            p.add(Shape::line(pts, st));
            p.line_segment([pos2(c.x - dir * s * 0.55, c.y - s * 0.15), pos2(c.x - dir * s * 0.15, c.y - s * 0.55)], st);
            p.line_segment([pos2(c.x - dir * s * 0.55, c.y - s * 0.15), pos2(c.x - dir * s * 0.15, c.y + s * 0.25)], st);
        }
        VecIcon::SoundOn | VecIcon::SoundOff => {
            let body = vec![
                pos2(c.x - s * 0.65, c.y - s * 0.28),
                pos2(c.x - s * 0.25, c.y - s * 0.28),
                pos2(c.x + s * 0.18, c.y - s * 0.65),
                pos2(c.x + s * 0.18, c.y + s * 0.65),
                pos2(c.x - s * 0.25, c.y + s * 0.28),
                pos2(c.x - s * 0.65, c.y + s * 0.28),
            ];
            p.add(Shape::closed_line(body, st));
            if matches!(icon, VecIcon::SoundOn) {
                p.add(Shape::line(vec![pos2(c.x + s * 0.48, c.y - s * 0.35), pos2(c.x + s * 0.62, c.y), pos2(c.x + s * 0.48, c.y + s * 0.35)], thin));
            } else {
                p.line_segment([pos2(c.x + s * 0.42, c.y - s * 0.35), pos2(c.x + s * 0.85, c.y + s * 0.35)], st);
                p.line_segment([pos2(c.x + s * 0.85, c.y - s * 0.35), pos2(c.x + s * 0.42, c.y + s * 0.35)], st);
            }
        }
        VecIcon::Agent => {
            p.rect_stroke(Rect::from_center_size(pos2(c.x, c.y + s * 0.1), vec2(s * 1.55, s * 1.15)), 3.0, st, StrokeKind::Middle);
            p.line_segment([pos2(c.x, c.y - s * 0.48), pos2(c.x, c.y - s * 0.82)], st);
            p.circle_filled(pos2(c.x, c.y - s * 0.86), 1.8, col);
            p.circle_filled(pos2(c.x - s * 0.32, c.y + s * 0.08), 1.7, col);
            p.circle_filled(pos2(c.x + s * 0.32, c.y + s * 0.08), 1.7, col);
        }
    }
}
