use eframe::egui::{self, Color32, Painter, Pos2, Stroke, Vec2};

use super::{ACCENT, ACCENT_LIGHT, SIDEBAR, alpha};

/// Draws a rounded-corner polyline by stroking each segment and adding round
/// caps/joins, which looks much softer than square line ends.
pub(crate) fn stroke_path(
    painter: &Painter,
    points: &[Pos2],
    color: Color32,
    width: f32,
    closed: bool,
) {
    if points.len() < 2 {
        return;
    }
    let stroke = Stroke::new(width, color);
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
    if closed {
        painter.line_segment([points[points.len() - 1], points[0]], stroke);
    }
    let r = width * 0.5;
    for &point in points {
        painter.circle_filled(point, r, color);
    }
}

/// Checkmark that fits a square of `size` centered on `center`.
pub(crate) fn paint_check(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    stroke_path(
        painter,
        &[p(-0.30, 0.02), p(-0.07, 0.25), p(0.33, -0.24)],
        color,
        width,
        false,
    );
}

pub(crate) fn paint_plus(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let half = size * 0.5;
    let stroke = Stroke::new(width, color);
    painter.line_segment(
        [center - Vec2::new(half, 0.0), center + Vec2::new(half, 0.0)],
        stroke,
    );
    painter.line_segment(
        [center - Vec2::new(0.0, half), center + Vec2::new(0.0, half)],
        stroke,
    );
}

pub(crate) fn paint_pencil(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    stroke_path(
        painter,
        &[
            p(-0.46, 0.46),
            p(-0.46, 0.20),
            p(0.20, -0.46),
            p(0.46, -0.20),
            p(-0.20, 0.46),
            p(-0.46, 0.46),
        ],
        color,
        width,
        false,
    );
    painter.line_segment([p(0.06, -0.32), p(0.32, -0.06)], Stroke::new(width, color));
}

pub(crate) fn paint_trash(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    painter.line_segment([p(-0.42, -0.26), p(0.42, -0.26)], stroke);
    stroke_path(
        painter,
        &[
            p(-0.14, -0.26),
            p(-0.14, -0.40),
            p(0.14, -0.40),
            p(0.14, -0.26),
        ],
        color,
        width,
        false,
    );
    stroke_path(
        painter,
        &[
            p(-0.32, -0.10),
            p(-0.27, 0.40),
            p(0.27, 0.40),
            p(0.32, -0.10),
        ],
        color,
        width,
        false,
    );
    painter.line_segment([p(-0.10, 0.04), p(-0.08, 0.26)], stroke);
    painter.line_segment([p(0.10, 0.04), p(0.08, 0.26)], stroke);
}

/// Sidebar icon for "All tasks".
pub(crate) fn paint_list_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    for y in [-0.32, 0.0, 0.32] {
        painter.circle_filled(p(-0.36, y), width * 0.62, color);
        painter.line_segment([p(-0.16, y), p(0.44, y)], stroke);
    }
}

/// Sidebar icon for "Active": an open checkbox.
pub(crate) fn paint_active_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    painter.circle_stroke(center, size * 0.36, Stroke::new(width, color));
    painter.circle_filled(center, width * 0.62, color);
}

/// Sidebar icon for "Completed": a checked circle.
pub(crate) fn paint_done_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    painter.circle_stroke(center, size * 0.38, Stroke::new(width, color));
    paint_check(
        painter,
        center + Vec2::new(-0.01 * size, 0.0),
        size * 0.62,
        color,
        width,
    );
}

// ---------------------------------------------------------------------------
// App icon
// ---------------------------------------------------------------------------

/// Paints the Tidy logo mark (rounded coral square with a forest-green check)
/// into a square of `size` centered at `center`.
pub(crate) fn paint_logo(painter: &Painter, center: Pos2, size: f32) {
    let rect = egui::Rect::from_center_size(center, Vec2::splat(size));
    painter.rect_filled(rect, size * 0.29, ACCENT);
    // A slight highlight on the top half for a tactile feel.
    let highlight = egui::Rect::from_min_max(
        rect.min + Vec2::splat(size * 0.08),
        Pos2::new(rect.max.x - size * 0.08, center.y - size * 0.02),
    );
    painter.rect_filled(highlight, size * 0.22, alpha(ACCENT_LIGHT, 70));
    paint_check(painter, center, size * 0.62, SIDEBAR, size * 0.125);
}
