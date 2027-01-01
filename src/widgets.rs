use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use eframe::epaint::Shadow;

use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconKind {
    Pencil,
    X,
    Archive,
    Palette,
    Keyboard,
    Download,
    Upload,
    PanelOpen,
    PanelClose,
}

pub(crate) fn paint_icon_kind(
    painter: &eframe::egui::Painter,
    center: eframe::egui::Pos2,
    size: f32,
    kind: IconKind,
    color: Color32,
) {
    match kind {
        IconKind::Pencil => paint_pencil(painter, center, size, color, 1.4),
        IconKind::X => paint_x(painter, center, size, color, 1.6),
        IconKind::Archive => paint_archive_icon(painter, center, size, color, 1.35),
        IconKind::Palette => paint_palette_icon(painter, center, size, color, 1.35),
        IconKind::Keyboard => paint_keyboard_icon(painter, center, size, color, 1.35),
        IconKind::Download => paint_download_icon(painter, center, size, color, 1.4),
        IconKind::Upload => paint_upload_icon(painter, center, size, color, 1.4),
        IconKind::PanelOpen => paint_panel_icon(painter, center, size, color, 1.4, true),
        IconKind::PanelClose => paint_panel_icon(painter, center, size, color, 1.4, false),
    }
}

pub(crate) fn icon_button(ui: &mut Ui, id: Id, kind: IconKind, tooltip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.1);
    let painter = ui.painter_at(rect);
    let danger = matches!(kind, IconKind::X);
    if hover > 0.0 {
        let fill = if danger {
            mix(FIELD_SOFT, DANGER_SOFT, hover)
        } else {
            mix(FIELD_SOFT, CARD, hover)
        };
        painter.circle_filled(rect.center(), 13.0, alpha(fill, (hover * 255.0) as u8));
    }
    let color = if danger {
        mix(FAINT, DANGER, hover)
    } else {
        mix(FAINT, INK, hover)
    };
    paint_icon_kind(&painter, rect.center(), 15.0, kind, color);
    response.clicked()
}

/// Malbec-style text button in the board header (transparent, gray hover).
pub(crate) fn toolbar_button(ui: &mut Ui, id: Id, label: &str, icon: Option<IconKind>) -> bool {
    let font = medium(13.0);
    let label_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), MUTED)
        .size()
        .x;
    let icon_w = if icon.is_some() { 22.0 } else { 0.0 };
    let width = label_w + icon_w + 20.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.1);
    let painter = ui.painter_at(rect);
    if hover > 0.0 {
        painter.rect_filled(rect, 6.0, mix(CARD, FIELD_SOFT, hover));
    }
    let color = mix(MUTED, INK, hover);
    let content_w = label_w + icon_w;
    let start_x = rect.center().x - content_w * 0.5;
    if let Some(kind) = icon {
        paint_icon_kind(
            &painter,
            pos2(start_x + 8.0, rect.center().y),
            15.0,
            kind,
            color,
        );
    }
    painter.text(
        pos2(start_x + icon_w, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    response.clicked()
}

pub(crate) fn soft_add_button(ui: &mut Ui, id: Id, label: &str) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Add a card");
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.1);
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter_at(rect);
    let fill = if pressed {
        mix(FIELD_SOFT, BORDER_STRONG, 0.8)
    } else {
        mix(FIELD_SOFT, BORDER, hover)
    };
    painter.rect_filled(rect, 6.0, fill);
    let color = mix(MUTED, INK, hover);
    let galley = painter.layout_no_wrap(label.to_owned(), medium(13.0), color);
    let start_x = rect.left() + 8.0;
    paint_plus(
        &painter,
        pos2(start_x + 6.0, rect.center().y),
        11.0,
        color,
        1.6,
    );
    painter.galley(
        pos2(start_x + 20.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    response.clicked()
}

pub(crate) fn coral_button(ui: &mut Ui, id: Id, rect: Rect, label: &str, plus: bool) -> bool {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter();
    let radius = 8.0;
    if hover > 0.0 {
        painter.add(
            Shadow {
                offset: [0, 4],
                blur: 16,
                spread: 0,
                color: alpha(ACCENT, (hover * 70.0).round() as u8),
            }
            .as_shape(rect, radius),
        );
    }
    let fill = if pressed {
        ACCENT_PRESSED
    } else {
        mix(ACCENT, ACCENT_HOVER, hover)
    };
    painter.rect_filled(rect, radius, fill);

    let galley = painter.layout_no_wrap(label.to_owned(), semibold(13.5), WHITE);
    let content_w = galley.size().x + if plus { 24.0 } else { 0.0 };
    let start_x = rect.center().x - content_w * 0.5;
    if plus {
        paint_plus(
            painter,
            pos2(start_x + 6.0, rect.center().y),
            11.0,
            WHITE,
            1.8,
        );
    }
    let text_x = if plus {
        start_x + 22.0
    } else {
        rect.center().x - galley.size().x * 0.5
    };
    painter.galley(
        pos2(text_x, rect.center().y - galley.size().y * 0.5),
        galley,
        WHITE,
    );
    response.clicked()
}

pub(crate) fn pill_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    label: &str,
    primary: bool,
    enabled: bool,
) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(id.with("hover"), enabled && response.hovered(), 0.1);
    let pressed = enabled && response.is_pointer_button_down_on();
    let painter = ui.painter();

    let (fill, text_color, stroke) = if primary {
        if !enabled {
            (FIELD_SOFT, FAINT, Stroke::NONE)
        } else if pressed {
            (ACCENT_PRESSED, WHITE, Stroke::NONE)
        } else {
            (mix(ACCENT, ACCENT_HOVER, hover), WHITE, Stroke::NONE)
        }
    } else {
        let fill = mix(CARD, FIELD_SOFT, hover);
        let text_color = mix(MUTED, INK, hover);
        let stroke = Stroke::new(1.0, mix(BORDER, BORDER_STRONG, hover));
        (fill, text_color, stroke)
    };

    if primary && enabled && hover > 0.0 {
        painter.add(
            Shadow {
                offset: [0, 3],
                blur: 12,
                spread: 0,
                color: alpha(ACCENT, (hover * 52.0).round() as u8),
            }
            .as_shape(rect, 8.0),
        );
    }
    painter.rect(rect, 8.0, fill, stroke, StrokeKind::Inside);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        semibold(12.5),
        text_color,
    );

    enabled && response.clicked()
}

pub(crate) fn soft_primary_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    label: &str,
    enabled: bool,
) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(id.with("hover"), enabled && response.hovered(), 0.1);
    let pressed = enabled && response.is_pointer_button_down_on();
    let fill = if !enabled {
        FIELD_SOFT
    } else if pressed {
        mix(blue_soft(), ACCENT_LIGHT, 0.45)
    } else {
        mix(blue_soft(), ACCENT_LIGHT, hover * 0.35)
    };
    let text_color = if enabled {
        mix(ACCENT_HOVER, ACCENT_PRESSED, hover)
    } else {
        FAINT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        semibold(12.5),
        text_color,
    );
    enabled && response.clicked()
}

pub(crate) fn danger_soft_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    label: &str,
    enabled: bool,
) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(id.with("hover"), enabled && response.hovered(), 0.1);
    let pressed = enabled && response.is_pointer_button_down_on();
    let fill = if !enabled {
        FIELD_SOFT
    } else if pressed {
        mix(DANGER_SOFT, DANGER, 0.18)
    } else {
        mix(DANGER_SOFT, DANGER, hover * 0.08)
    };
    let text_color = if enabled { DANGER } else { FAINT };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        semibold(12.5),
        text_color,
    );
    enabled && response.clicked()
}

pub(crate) fn danger_button(ui: &mut Ui, id: Id, rect: Rect, label: &str, enabled: bool) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(id.with("hover"), enabled && response.hovered(), 0.1);
    let pressed = enabled && response.is_pointer_button_down_on();
    let fill = if !enabled {
        FIELD_SOFT
    } else if pressed {
        mix(DANGER, INK, 0.25)
    } else {
        mix(DANGER, INK, hover * 0.15)
    };
    let text_color = if enabled { WHITE } else { FAINT };
    let painter = ui.painter();
    if enabled && hover > 0.0 {
        painter.add(
            Shadow {
                offset: [0, 3],
                blur: 12,
                spread: 0,
                color: alpha(DANGER, (hover * 52.0).round() as u8),
            }
            .as_shape(rect, 8.0),
        );
    }
    painter.rect_filled(rect, 8.0, fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        semibold(12.5),
        text_color,
    );
    enabled && response.clicked()
}

fn blue_soft() -> Color32 {
    Color32::from_rgb(0xDB, 0xEA, 0xFE)
}
