use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use eframe::epaint::Shadow;

use crate::theme::*;

pub(crate) enum IconKind {
    Pencil,
    Trash,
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
    if hover > 0.0 {
        painter.circle_filled(
            rect.center(),
            13.0,
            alpha(FIELD_SOFT, (hover * 255.0).round() as u8),
        );
    }
    match kind {
        IconKind::Pencil => {
            let color = mix(FAINT, ACCENT_TEXT, hover);
            paint_pencil(&painter, rect.center(), 15.0, color, 1.4);
        }
        IconKind::Trash => {
            let color = mix(FAINT, DANGER, hover);
            paint_trash(&painter, rect.center(), 15.0, color, 1.35);
        }
    }
    response.clicked()
}

pub(crate) fn soft_add_button(ui: &mut Ui, id: Id, label: &str) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter_at(rect);
    let fill = if pressed {
        mix(FIELD_SOFT, ACCENT_SOFT, 0.8)
    } else {
        mix(FIELD_SOFT, ACCENT_SOFT, hover)
    };
    painter.rect_filled(rect, 10.0, fill);
    let color = mix(MUTED, ACCENT_TEXT, hover);
    let galley = painter.layout_no_wrap(label.to_owned(), medium(12.5), color);
    let content_w = galley.size().x + 20.0;
    let start_x = rect.center().x - content_w * 0.5;
    paint_plus(
        &painter,
        pos2(start_x + 5.0, rect.center().y),
        10.0,
        color,
        1.7,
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
    let radius = rect.height() * 0.5;
    if hover > 0.0 {
        painter.add(
            Shadow {
                offset: [0, 4],
                blur: 16,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(232, 112, 75, (hover * 70.0).round() as u8),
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
                color: Color32::from_rgba_unmultiplied(232, 112, 75, (hover * 52.0).round() as u8),
            }
            .as_shape(rect, 11.0),
        );
    }
    painter.rect(rect, 11.0, fill, stroke, StrokeKind::Inside);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        semibold(12.5),
        text_color,
    );

    enabled && response.clicked()
}
