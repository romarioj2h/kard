//! Visual language: palette, embedded fonts, global style, app icon and icons.

#![allow(dead_code)]

mod icon_image;
mod icons;

use std::sync::Arc;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, Vec2, epaint::Shadow,
};

pub(crate) use icon_image::{app_icon, app_icon_png};
pub(crate) use icons::*;

// ---------------------------------------------------------------------------
// Palette (matches Malbec's Tailwind gray/blue look)
// ---------------------------------------------------------------------------

pub const SIDEBAR: Color32 = Color32::from_rgb(0x1F, 0x29, 0x37);
pub const SIDEBAR_RAISED: Color32 = Color32::from_rgb(0x37, 0x41, 0x51);
pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const SIDEBAR_MUTED: Color32 = Color32::from_rgb(0x9C, 0xA3, 0xAF);
pub const SIDEBAR_FAINT: Color32 = Color32::from_rgb(0x6B, 0x72, 0x80);

pub const BG: Color32 = Color32::from_rgb(0xF9, 0xFA, 0xFB);
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const INK: Color32 = Color32::from_rgb(0x1F, 0x29, 0x37);
pub const MUTED: Color32 = Color32::from_rgb(0x6B, 0x72, 0x80);
pub const FAINT: Color32 = Color32::from_rgb(0x9C, 0xA3, 0xAF);
pub const BORDER: Color32 = Color32::from_rgb(0xE5, 0xE7, 0xEB);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0xD1, 0xD5, 0xDB);
pub const HAIRLINE: Color32 = Color32::from_rgb(0xE5, 0xE7, 0xEB);
pub const FIELD_SOFT: Color32 = Color32::from_rgb(0xF3, 0xF4, 0xF6);

pub const ACCENT: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x1D, 0x4E, 0xD8);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x1E, 0x40, 0xAF);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xEF, 0xF6, 0xFF);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0x93, 0xC5, 0xFD);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);

pub const SUCCESS: Color32 = Color32::from_rgb(0x16, 0xA3, 0x4A);
pub const SUCCESS_HOVER: Color32 = Color32::from_rgb(0x15, 0x80, 0x3D);
pub const SUCCESS_SOFT: Color32 = Color32::from_rgb(0xDC, 0xFC, 0xE7);
pub const DANGER: Color32 = Color32::from_rgb(0xDC, 0x26, 0x26);
pub const DANGER_SOFT: Color32 = Color32::from_rgb(0xFE, 0xE2, 0xE2);
pub const WARNING_TEXT: Color32 = Color32::from_rgb(0xC2, 0x41, 0x0C);
pub const WARNING_SOFT: Color32 = Color32::from_rgb(0xFF, 0xED, 0xD5);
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

/// Applies the light Tailwind-like theme used throughout the app.
pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut style = (*ctx.global_style()).clone();

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.interaction.tooltip_delay = 0.7;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.0;
    style.spacing.scroll.interact_background_opacity = 0.12;
    style.spacing.scroll.dormant_handle_opacity = 0.25;
    style.spacing.scroll.active_handle_opacity = 0.6;
    style.spacing.scroll.interact_handle_opacity = 0.9;
    // Disable scroll-area edge fades: they paint the panel background color
    // over custom board backgrounds as light bars at the scrolling edges.
    style.spacing.scroll.fade.strength = 0.0;
    style.spacing.scroll.fade.size = 0.0;

    style
        .text_styles
        .insert(egui::TextStyle::Body, regular(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, medium(13.5));
    style
        .text_styles
        .insert(egui::TextStyle::Small, regular(12.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, bold(24.0));

    let visuals = &mut style.visuals;
    *visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = CARD;
    visuals.faint_bg_color = FIELD_SOFT;
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x25, 0x63, 0xEB, 74);
    visuals.selection.stroke = Stroke::new(1.0, INK);
    visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT);
    visuals.hyperlink_color = ACCENT_TEXT;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = egui::CornerRadius::same(10);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);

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
        offset: [0, 2],
        blur: 10,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(31, 41, 55, alpha_value),
    }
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
