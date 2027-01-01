use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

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

pub(crate) fn icon_button(ui: &mut Ui, _id: Id, kind: IconKind, tooltip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let hovered = response.hovered();
    let painter = ui.painter_at(rect);
    let danger = matches!(kind, IconKind::X);
    if hovered {
        let fill = if danger { DANGER_SOFT } else { CARD };
        painter.circle_filled(rect.center(), 13.0, fill);
    }
    let color = if danger {
        if hovered { DANGER } else { FAINT }
    } else if hovered {
        INK
    } else {
        FAINT
    };
    paint_icon_kind(&painter, rect.center(), 15.0, kind, color);
    response.clicked()
}

/// Malbec-style text button in the board header (transparent, gray hover).
pub(crate) fn toolbar_button(ui: &mut Ui, _id: Id, label: &str, icon: Option<IconKind>) -> bool {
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
    let hovered = response.hovered();
    let painter = ui.painter_at(rect);
    if hovered {
        painter.rect_filled(rect, 6.0, FIELD_SOFT);
    }
    let color = if hovered { INK } else { MUTED };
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

pub(crate) fn soft_add_button(ui: &mut Ui, _id: Id, label: &str) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter_at(rect);
    let fill = if pressed {
        mix(FIELD_SOFT, BORDER_STRONG, 0.8)
    } else if hovered {
        BORDER
    } else {
        FIELD_SOFT
    };
    painter.rect_filled(rect, 6.0, fill);
    let color = if hovered { INK } else { MUTED };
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

pub(crate) fn coral_button(ui: &mut Ui, _id: Id, rect: Rect, label: &str, plus: bool) -> bool {
    let response = ui
        .interact(rect, _id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter();
    let radius = 8.0;
    let fill = if pressed {
        ACCENT_PRESSED
    } else if hovered {
        ACCENT_HOVER
    } else {
        ACCENT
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
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let painter = ui.painter();

    let (fill, text_color, stroke) = if primary {
        if !enabled {
            (FIELD_SOFT, FAINT, Stroke::NONE)
        } else if pressed {
            (ACCENT_PRESSED, WHITE, Stroke::NONE)
        } else if hovered {
            (ACCENT_HOVER, WHITE, Stroke::NONE)
        } else {
            (ACCENT, WHITE, Stroke::NONE)
        }
    } else {
        let fill = if hovered { FIELD_SOFT } else { CARD };
        let text_color = if hovered { INK } else { MUTED };
        let stroke = Stroke::new(1.0, if hovered { BORDER_STRONG } else { BORDER });
        (fill, text_color, stroke)
    };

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
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let fill = if !enabled {
        FIELD_SOFT
    } else if pressed {
        mix(blue_soft(), ACCENT_LIGHT, 0.45)
    } else if hovered {
        mix(blue_soft(), ACCENT_LIGHT, 0.35)
    } else {
        blue_soft()
    };
    let text_color = if enabled {
        if hovered {
            ACCENT_PRESSED
        } else {
            ACCENT_HOVER
        }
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
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let fill = if !enabled {
        FIELD_SOFT
    } else if pressed {
        mix(DANGER_SOFT, DANGER, 0.18)
    } else if hovered {
        mix(DANGER_SOFT, DANGER, 0.08)
    } else {
        DANGER_SOFT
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
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let fill = if !enabled {
        FIELD_SOFT
    } else if pressed {
        mix(DANGER, INK, 0.25)
    } else if hovered {
        mix(DANGER, INK, 0.15)
    } else {
        DANGER
    };
    let text_color = if enabled { WHITE } else { FAINT };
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

fn blue_soft() -> Color32 {
    Color32::from_rgb(0xDB, 0xEA, 0xFE)
}
