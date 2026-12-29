//! Visual language: palette, embedded fonts, global style, app icon and icons.

#![allow(dead_code)]

use std::sync::Arc;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Stroke, Vec2,
    epaint::Shadow,
};

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

pub const SIDEBAR: Color32 = Color32::from_rgb(0x14, 0x32, 0x2B);
pub const SIDEBAR_RAISED: Color32 = Color32::from_rgb(0x1B, 0x3D, 0x34);
pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(0xF6, 0xF0, 0xE8);
pub const SIDEBAR_MUTED: Color32 = Color32::from_rgb(0x9C, 0xB4, 0xAB);
pub const SIDEBAR_FAINT: Color32 = Color32::from_rgb(0x7C, 0x99, 0x8F);

pub const BG: Color32 = Color32::from_rgb(0xF6, 0xF2, 0xEC);
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const INK: Color32 = Color32::from_rgb(0x1E, 0x2B, 0x27);
pub const MUTED: Color32 = Color32::from_rgb(0x78, 0x84, 0x7E);
pub const FAINT: Color32 = Color32::from_rgb(0xA4, 0xAB, 0xA6);
pub const BORDER: Color32 = Color32::from_rgb(0xE7, 0xE0, 0xD6);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0xD3, 0xC9, 0xBC);
pub const HAIRLINE: Color32 = Color32::from_rgb(0xE9, 0xE2, 0xD9);
pub const FIELD_SOFT: Color32 = Color32::from_rgb(0xF0, 0xEA, 0xE1);

pub const ACCENT: Color32 = Color32::from_rgb(0xE8, 0x70, 0x4B);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xD8, 0x5E, 0x39);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0xC7, 0x52, 0x2F);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xFB, 0xE9, 0xE1);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0xF6, 0x9A, 0x72);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xC9, 0x5E, 0x3C);

pub const SUCCESS: Color32 = Color32::from_rgb(0x2F, 0x6B, 0x5B);
pub const SUCCESS_HOVER: Color32 = Color32::from_rgb(0x27, 0x5B, 0x4D);
pub const SUCCESS_SOFT: Color32 = Color32::from_rgb(0xE8, 0xF2, 0xEE);
pub const DANGER: Color32 = Color32::from_rgb(0xC4, 0x4B, 0x40);
pub const DANGER_SOFT: Color32 = Color32::from_rgb(0xFB, 0xE8, 0xE5);
pub const WARNING_TEXT: Color32 = Color32::from_rgb(0x8A, 0x4A, 0x2A);
pub const WARNING_SOFT: Color32 = Color32::from_rgb(0xFB, 0xEE, 0xE3);
pub const WHITE: Color32 = Color32::WHITE;

// ---------------------------------------------------------------------------
// Fonts
// ---------------------------------------------------------------------------

pub const INTER: &str = "Inter";
pub const INTER_MEDIUM: &str = "Inter Medium";
pub const INTER_SEMIBOLD: &str = "Inter SemiBold";
pub const INTER_BOLD: &str = "Inter Bold";

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER.into()))
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER_MEDIUM.into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER_SEMIBOLD.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INTER_BOLD.into()))
}

/// Installs Inter (regular, medium, semi-bold, bold) and makes it the default
/// proportional font, with egui's bundled emoji fonts kept as fallbacks.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallbacks: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|name| !name.starts_with("Ubuntu"))
        .collect();

    let inter = [
        (
            "inter-regular",
            INTER,
            include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice(),
        ),
        (
            "inter-medium",
            INTER_MEDIUM,
            include_bytes!("../assets/fonts/Inter-Medium.ttf").as_slice(),
        ),
        (
            "inter-semibold",
            INTER_SEMIBOLD,
            include_bytes!("../assets/fonts/Inter-SemiBold.ttf").as_slice(),
        ),
        (
            "inter-bold",
            INTER_BOLD,
            include_bytes!("../assets/fonts/Inter-Bold.ttf").as_slice(),
        ),
    ];

    for (key, family, bytes) in inter {
        fonts
            .font_data
            .insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));

        let mut chain = vec![key.to_owned()];
        chain.extend(fallbacks.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family.into()), chain);
    }

    if let Some(chain) = fonts.families.get_mut(&FontFamily::Proportional) {
        chain.insert(0, "inter-regular".to_owned());
    }

    ctx.set_fonts(fonts);
}

/// Applies the light, warm theme used throughout the app.
pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut style = (*ctx.global_style()).clone();

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.interaction.tooltip_delay = 0.7;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.35;
    style.spacing.scroll.interact_background_opacity = 0.5;
    style.spacing.scroll.dormant_handle_opacity = 0.25;
    style.spacing.scroll.active_handle_opacity = 0.6;
    style.spacing.scroll.interact_handle_opacity = 0.9;

    style
        .text_styles
        .insert(egui::TextStyle::Body, regular(14.5));
    style
        .text_styles
        .insert(egui::TextStyle::Button, medium(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, regular(12.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, bold(28.0));

    let visuals = &mut style.visuals;
    *visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = CARD;
    visuals.faint_bg_color = FIELD_SOFT;
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xE8, 0x70, 0x4B, 74);
    visuals.selection.stroke = Stroke::new(1.0, INK);
    visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT);
    visuals.hyperlink_color = ACCENT_TEXT;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = egui::CornerRadius::same(12);

    ctx.set_global_style(style);
}

// ---------------------------------------------------------------------------
// Small color helpers
// ---------------------------------------------------------------------------

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

pub fn soft_shadow(alpha_value: u8) -> Shadow {
    Shadow {
        offset: [0, 3],
        blur: 14,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(31, 42, 39, alpha_value),
    }
}

// ---------------------------------------------------------------------------
// Icon painting
// ---------------------------------------------------------------------------

/// Draws a rounded-corner polyline by stroking each segment and adding round
/// caps/joins, which looks much softer than square line ends.
pub fn stroke_path(painter: &Painter, points: &[Pos2], color: Color32, width: f32, closed: bool) {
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
pub fn paint_check(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    stroke_path(
        painter,
        &[p(-0.30, 0.02), p(-0.07, 0.25), p(0.33, -0.24)],
        color,
        width,
        false,
    );
}

pub fn paint_plus(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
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

pub fn paint_pencil(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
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

pub fn paint_trash(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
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
pub fn paint_list_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * size;
    let stroke = Stroke::new(width, color);
    for y in [-0.32, 0.0, 0.32] {
        painter.circle_filled(p(-0.36, y), width * 0.62, color);
        painter.line_segment([p(-0.16, y), p(0.44, y)], stroke);
    }
}

/// Sidebar icon for "Active": an open checkbox.
pub fn paint_active_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    painter.circle_stroke(center, size * 0.36, Stroke::new(width, color));
    painter.circle_filled(center, width * 0.62, color);
}

/// Sidebar icon for "Completed": a checked circle.
pub fn paint_done_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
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
pub fn paint_logo(painter: &Painter, center: Pos2, size: f32) {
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

/// Builds the window/taskbar icon procedurally, so no binary image is needed.
pub fn app_icon() -> egui::IconData {
    const SIZE: usize = 128;
    let rgba = render_app_icon_rgba(SIZE);
    egui::IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

/// Renders the procedural app icon as PNG bytes (used for Linux desktop integration).
pub fn app_icon_png(size: u32) -> Result<Vec<u8>, String> {
    use image::ImageEncoder as _;
    let rgba = render_app_icon_rgba(size as usize);
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png);
    encoder
        .write_image(&rgba, size, size, image::ExtendedColorType::Rgba8)
        .map_err(|err| format!("Could not encode app icon: {err}"))?;
    Ok(png)
}

fn render_app_icon_rgba(size: usize) -> Vec<u8> {
    let scale = size as f32 / 128.0;
    let stroke = 7.5 * scale;
    let check = [
        Vec2::new(35.0 * scale, 65.0 * scale),
        Vec2::new(54.0 * scale, 84.0 * scale),
        Vec2::new(94.0 * scale, 42.0 * scale),
    ];
    let mut rgba = Vec::with_capacity(size * size * 4);

    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let center = Vec2::splat(size as f32 * 0.5);
            let half = Vec2::splat(size as f32 * 0.44);
            let d_rect = rounded_box_sdf(p - center, half, 27.0 * scale);
            let coverage_rect = (0.6 * scale - d_rect).clamp(0.0, 1.0);

            if coverage_rect <= 0.0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            let t = (y as f32 / (size - 1) as f32).clamp(0.0, 1.0);
            let top = [0.95_f32, 0.50, 0.32];
            let bottom = [0.86_f32, 0.37, 0.22];
            let cream = [0.98_f32, 0.95, 0.90];

            let d_check = distance_to_polyline(p, &check) - stroke;
            let coverage_check = (0.6 * scale - d_check).clamp(0.0, 1.0);
            let rgb: Vec<f32> = (0..3)
                .map(|channel| {
                    let fill = top[channel] + (bottom[channel] - top[channel]) * t;
                    fill + (cream[channel] - fill) * coverage_check
                })
                .collect();

            for channel in rgb {
                rgba.push((channel.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
            rgba.push((coverage_rect * 255.0).round() as u8);
        }
    }

    rgba
}

/// Signed distance to a rounded box centered at the origin.
fn rounded_box_sdf(p: Vec2, half: Vec2, radius: f32) -> f32 {
    let q = Vec2::new(p.x.abs() - half.x + radius, p.y.abs() - half.y + radius);
    let outside = Vec2::new(q.x.max(0.0), q.y.max(0.0)).length();
    outside + q.x.max(q.y).min(0.0) - radius
}

fn distance_to_polyline(p: Vec2, points: &[Vec2]) -> f32 {
    points
        .windows(2)
        .map(|pair| distance_to_segment(p, pair[0], pair[1]))
        .fold(f32::INFINITY, f32::min)
}

fn distance_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_icon_png_is_valid() {
        let png = app_icon_png(64).unwrap();
        let decoded = image::load_from_memory(&png).unwrap();
        assert_eq!(decoded.width(), 64);
        assert_eq!(decoded.height(), 64);
    }
}
