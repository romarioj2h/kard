use eframe::egui::{self, Color32, Painter, Pos2, Stroke, Vec2};

use super::{ACCENT, ACCENT_LIGHT, alpha};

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

/// Simple X icon (close/delete).
pub(crate) fn paint_x(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    painter.line_segment([p(-0.36, -0.36), p(0.36, 0.36)], stroke);
    painter.line_segment([p(0.36, -0.36), p(-0.36, 0.36)], stroke);
}

pub(crate) fn paint_archive_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    stroke_path(
        painter,
        &[
            p(-0.44, -0.36),
            p(0.44, -0.36),
            p(0.44, -0.16),
            p(-0.44, -0.16),
        ],
        color,
        width,
        true,
    );
    stroke_path(
        painter,
        &[
            p(-0.36, -0.16),
            p(-0.36, 0.40),
            p(0.36, 0.40),
            p(0.36, -0.16),
        ],
        color,
        width,
        false,
    );
    painter.line_segment([p(-0.14, 0.06), p(0.14, 0.06)], stroke);
}

pub(crate) fn paint_palette_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    painter.circle_stroke(center, size * 0.38, Stroke::new(width, color));
    painter.circle_filled(center + Vec2::new(-0.14, -0.14) * size, size * 0.07, color);
    painter.circle_filled(center + Vec2::new(0.14, -0.14) * size, size * 0.07, color);
    painter.circle_filled(center + Vec2::new(0.0, 0.14) * size, size * 0.07, color);
}

pub(crate) fn paint_keyboard_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    stroke_path(
        painter,
        &[
            p(-0.46, -0.28),
            p(0.46, -0.28),
            p(0.46, 0.28),
            p(-0.46, 0.28),
        ],
        color,
        width,
        true,
    );
    for x in [-0.28, -0.1, 0.1, 0.28] {
        painter.circle_filled(p(x, -0.08), width * 0.55, color);
    }
    painter.line_segment([p(-0.2, 0.12), p(0.2, 0.12)], Stroke::new(width, color));
}

pub(crate) fn paint_download_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    painter.line_segment([p(0.0, -0.40), p(0.0, 0.16)], stroke);
    stroke_path(
        painter,
        &[p(-0.22, -0.04), p(0.0, 0.18), p(0.22, -0.04)],
        color,
        width,
        false,
    );
    stroke_path(
        painter,
        &[p(-0.40, 0.20), p(-0.40, 0.40), p(0.40, 0.40), p(0.40, 0.20)],
        color,
        width,
        false,
    );
}

pub(crate) fn paint_upload_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    painter.line_segment([p(0.0, 0.16), p(0.0, -0.40)], stroke);
    stroke_path(
        painter,
        &[p(-0.22, -0.18), p(0.0, -0.40), p(0.22, -0.18)],
        color,
        width,
        false,
    );
    stroke_path(
        painter,
        &[p(-0.40, 0.20), p(-0.40, 0.40), p(0.40, 0.40), p(0.40, 0.20)],
        color,
        width,
        false,
    );
}

pub(crate) fn paint_panel_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    width: f32,
    collapsed: bool,
) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    stroke_path(
        painter,
        &[
            p(-0.46, -0.34),
            p(0.46, -0.34),
            p(0.46, 0.34),
            p(-0.46, 0.34),
        ],
        color,
        width,
        true,
    );
    painter.line_segment([p(-0.14, -0.34), p(-0.14, 0.34)], Stroke::new(width, color));
    let dir = if collapsed { 0.22 } else { -0.22 };
    stroke_path(
        painter,
        &[
            p(dir + 0.12, -0.14),
            p(dir - 0.10, 0.0),
            p(dir + 0.12, 0.14),
        ],
        color,
        width,
        false,
    );
}

// ---------------------------------------------------------------------------
// App icon
// ---------------------------------------------------------------------------

/// Paints the Kard logo mark (rounded blue square with three white bars)
/// into a square of `size` centered at `center`.
pub(crate) fn paint_logo(painter: &Painter, center: Pos2, size: f32) {
    let rect = egui::Rect::from_center_size(center, Vec2::splat(size));
    painter.rect_filled(rect, size * 0.24, ACCENT);
    let highlight = egui::Rect::from_min_max(
        rect.min + Vec2::splat(size * 0.08),
        Pos2::new(rect.max.x - size * 0.08, center.y - size * 0.02),
    );
    painter.rect_filled(highlight, size * 0.20, alpha(ACCENT_LIGHT, 70));
    let bar_w = size * 0.13;
    let gap = size * 0.085;
    let total_w = bar_w * 3.0 + gap * 2.0;
    let start_x = center.x - total_w * 0.5;
    let heights = [0.42, 0.32, 0.24];
    for (i, factor) in heights.into_iter().enumerate() {
        let h = size * factor;
        let x = start_x + i as f32 * (bar_w + gap);
        let bar = egui::Rect::from_min_size(Pos2::new(x, center.y - h * 0.5), Vec2::new(bar_w, h));
        painter.rect_filled(bar, bar_w * 0.45, Color32::WHITE);
    }
}
