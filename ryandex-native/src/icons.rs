use eframe::egui::{pos2, Color32, Painter, Rect, Shape, Stroke, Vec2};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy)]
pub enum Icon {
    Search,
    Wave,
    Heart,
    HeartFilled,
    Lyrics,
    Queue,
    Prev,
    Next,
    Play,
    Pause,
    Shuffle,
    ShuffleCross,
    Repeat,
    RepeatOne,
    More,
    VolumeHigh,
    VolumeLow,
    VolumeMute,
}

/// Draws a crisp, stroke-consistent vector icon inside `rect` (no emojis or missing glyphs).
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((s * 0.19).clamp(1.3, 1.9), color);

    match icon {
        Icon::Search => {
            let lens_c = pos2(c.x - s * 0.16, c.y - s * 0.16);
            let r = s * 0.46;
            painter.circle_stroke(lens_c, r, stroke);
            let dir = Vec2::new(0.707, 0.707);
            painter.line_segment([lens_c + dir * r, pos2(c.x + s * 0.72, c.y + s * 0.72)], stroke);
        }
        Icon::Wave => {
            let bars = [
                (-0.62, 0.28),
                (-0.31, 0.58),
                (0.00, 0.80),
                (0.31, 0.48),
                (0.62, 0.24),
            ];
            for (dx, h) in bars {
                let x = c.x + s * dx;
                let half = s * h;
                painter.line_segment([pos2(x, c.y - half), pos2(x, c.y + half)], stroke);
            }
        }
        Icon::Heart | Icon::HeartFilled => {
            let mut pts = Vec::with_capacity(28);
            for i in 0..28 {
                let t = (i as f32 / 28.0) * TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
                pts.push(pos2(c.x + x * (s / 20.0), c.y + y * (s / 20.0) - s * 0.04));
            }
            if matches!(icon, Icon::HeartFilled) {
                painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            } else {
                painter.add(Shape::closed_line(pts, stroke));
            }
        }
        Icon::Lyrics => {
            let lines = [
                (-0.68, 0.68, -0.46),
                (-0.68, 0.36, 0.00),
                (-0.68, 0.54, 0.46),
            ];
            for (x0, x1, dy) in lines {
                let y = c.y + s * dy;
                painter.line_segment([pos2(c.x + s * x0, y), pos2(c.x + s * x1, y)], stroke);
            }
        }
        Icon::Queue => {
            for dy in [-0.46, 0.0, 0.46] {
                let y = c.y + s * dy;
                let x0 = if dy < 0.0 { -0.25 } else { -0.68 };
                painter.line_segment([pos2(c.x + s * x0, y), pos2(c.x + s * 0.68, y)], stroke);
            }
            // Mini play arrow on top-left
            let tri = vec![
                pos2(c.x - s * 0.68, c.y - s * 0.68),
                pos2(c.x - s * 0.68, c.y - s * 0.24),
                pos2(c.x - s * 0.36, c.y - s * 0.46),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        Icon::Play => {
            let tri = vec![
                pos2(c.x - s * 0.42, c.y - s * 0.64),
                pos2(c.x - s * 0.42, c.y + s * 0.64),
                pos2(c.x + s * 0.62, c.y),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        Icon::Pause => {
            let w = s * 0.26;
            let h = s * 0.62;
            let gap = s * 0.18;
            painter.rect_filled(
                Rect::from_min_max(pos2(c.x - gap - w, c.y - h), pos2(c.x - gap, c.y + h)),
                1.5,
                color,
            );
            painter.rect_filled(
                Rect::from_min_max(pos2(c.x + gap, c.y - h), pos2(c.x + gap + w, c.y + h)),
                1.5,
                color,
            );
        }
        Icon::Next => {
            let tri = vec![
                pos2(c.x - s * 0.54, c.y - s * 0.56),
                pos2(c.x - s * 0.54, c.y + s * 0.56),
                pos2(c.x + s * 0.32, c.y),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
            let bx = c.x + s * 0.48;
            painter.rect_filled(
                Rect::from_min_max(pos2(bx - s * 0.09, c.y - s * 0.56), pos2(bx + s * 0.09, c.y + s * 0.56)),
                1.0,
                color,
            );
        }
        Icon::Prev => {
            let bx = c.x - s * 0.48;
            painter.rect_filled(
                Rect::from_min_max(pos2(bx - s * 0.09, c.y - s * 0.56), pos2(bx + s * 0.09, c.y + s * 0.56)),
                1.0,
                color,
            );
            let tri = vec![
                pos2(c.x + s * 0.54, c.y - s * 0.56),
                pos2(c.x + s * 0.54, c.y + s * 0.56),
                pos2(c.x - s * 0.32, c.y),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        Icon::Shuffle => {
            // Refresh / next wave arrows
            let r = s * 0.56;
            let mut pts = Vec::with_capacity(18);
            for i in 0..18 {
                let a = -0.35 + (i as f32 / 17.0) * (TAU * 0.78);
                pts.push(pos2(c.x + a.cos() * r, c.y + a.sin() * r));
            }
            let tip = *pts.last().unwrap();
            painter.add(Shape::line(pts, stroke));
            painter.line_segment([tip, pos2(tip.x + s * 0.32, tip.y - s * 0.08)], stroke);
            painter.line_segment([tip, pos2(tip.x + s * 0.05, tip.y - s * 0.32)], stroke);
        }
        Icon::ShuffleCross => {
            // Two crossing diagonal arrows (standard Shuffle icon)
            painter.line_segment([pos2(c.x - s * 0.68, c.y - s * 0.44), pos2(c.x - s * 0.25, c.y - s * 0.44)], stroke);
            painter.line_segment([pos2(c.x - s * 0.25, c.y - s * 0.44), pos2(c.x + s * 0.25, c.y + s * 0.44)], stroke);
            painter.line_segment([pos2(c.x + s * 0.25, c.y + s * 0.44), pos2(c.x + s * 0.68, c.y + s * 0.44)], stroke);
            painter.line_segment([pos2(c.x - s * 0.68, c.y + s * 0.44), pos2(c.x - s * 0.25, c.y + s * 0.44)], stroke);
            painter.line_segment([pos2(c.x - s * 0.25, c.y + s * 0.44), pos2(c.x + s * 0.25, c.y - s * 0.44)], stroke);
            painter.line_segment([pos2(c.x + s * 0.25, c.y - s * 0.44), pos2(c.x + s * 0.68, c.y - s * 0.44)], stroke);
            // Arrowheads
            painter.line_segment([pos2(c.x + s * 0.44, c.y - s * 0.66), pos2(c.x + s * 0.68, c.y - s * 0.44)], stroke);
            painter.line_segment([pos2(c.x + s * 0.44, c.y - s * 0.22), pos2(c.x + s * 0.68, c.y - s * 0.44)], stroke);
            painter.line_segment([pos2(c.x + s * 0.44, c.y + s * 0.22), pos2(c.x + s * 0.68, c.y + s * 0.44)], stroke);
            painter.line_segment([pos2(c.x + s * 0.44, c.y + s * 0.66), pos2(c.x + s * 0.68, c.y + s * 0.44)], stroke);
        }
        Icon::Repeat | Icon::RepeatOne => {
            let pts_top = vec![
                pos2(c.x - s * 0.64, c.y - s * 0.08),
                pos2(c.x - s * 0.64, c.y - s * 0.42),
                pos2(c.x + s * 0.56, c.y - s * 0.42),
            ];
            let pts_bot = vec![
                pos2(c.x + s * 0.64, c.y + s * 0.08),
                pos2(c.x + s * 0.64, c.y + s * 0.42),
                pos2(c.x - s * 0.56, c.y + s * 0.42),
            ];
            painter.add(Shape::line(pts_top, stroke));
            painter.add(Shape::line(pts_bot, stroke));
            painter.line_segment([pos2(c.x + s * 0.34, c.y - s * 0.64), pos2(c.x + s * 0.58, c.y - s * 0.42)], stroke);
            painter.line_segment([pos2(c.x + s * 0.34, c.y - s * 0.20), pos2(c.x + s * 0.58, c.y - s * 0.42)], stroke);
            painter.line_segment([pos2(c.x - s * 0.34, c.y + s * 0.20), pos2(c.x - s * 0.58, c.y + s * 0.42)], stroke);
            painter.line_segment([pos2(c.x - s * 0.34, c.y + s * 0.64), pos2(c.x - s * 0.58, c.y + s * 0.42)], stroke);
            if matches!(icon, Icon::RepeatOne) {
                painter.text(
                    c,
                    eframe::egui::Align2::CENTER_CENTER,
                    "1",
                    eframe::egui::FontId::proportional((s * 0.95).max(8.0)),
                    color,
                );
            }
        }
        Icon::More => {
            let r = (s * 0.16).max(1.5);
            for dy in [-0.52, 0.0, 0.52] {
                painter.circle_filled(pos2(c.x, c.y + s * dy), r, color);
            }
        }
        Icon::VolumeHigh | Icon::VolumeLow | Icon::VolumeMute => {
            let poly = vec![
                pos2(c.x - s * 0.68, c.y - s * 0.24),
                pos2(c.x - s * 0.32, c.y - s * 0.24),
                pos2(c.x + s * 0.08, c.y - s * 0.56),
                pos2(c.x + s * 0.08, c.y + s * 0.56),
                pos2(c.x - s * 0.32, c.y + s * 0.24),
                pos2(c.x - s * 0.68, c.y + s * 0.24),
            ];
            painter.add(Shape::convex_polygon(poly, color, Stroke::NONE));
            match icon {
                Icon::VolumeMute => {
                    painter.line_segment(
                        [pos2(c.x + s * 0.30, c.y - s * 0.26), pos2(c.x + s * 0.72, c.y + s * 0.26)],
                        stroke,
                    );
                    painter.line_segment(
                        [pos2(c.x + s * 0.72, c.y - s * 0.26), pos2(c.x + s * 0.30, c.y + s * 0.26)],
                        stroke,
                    );
                }
                Icon::VolumeLow => {
                    let mut pts = Vec::with_capacity(9);
                    for i in 0..9 {
                        let a = -0.85 + (i as f32 / 8.0) * 1.7;
                        pts.push(pos2(c.x + s * 0.14 + a.cos() * s * 0.28, c.y + a.sin() * s * 0.28));
                    }
                    painter.add(Shape::line(pts, stroke));
                }
                Icon::VolumeHigh => {
                    for rad in [0.28, 0.54] {
                        let mut pts = Vec::with_capacity(9);
                        for i in 0..9 {
                            let a = -0.82 + (i as f32 / 8.0) * 1.64;
                            pts.push(pos2(c.x + s * 0.14 + a.cos() * s * rad, c.y + a.sin() * s * rad));
                        }
                        painter.add(Shape::line(pts, stroke));
                    }
                }
                _ => {}
            }
        }
    }
}
