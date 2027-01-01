use eframe::egui::{
    Color32, CursorIcon, Frame, Margin, Response, RichText, Sense, Stroke, StrokeKind, TextEdit,
    Ui, vec2,
};

use crate::markdown::{MarkdownEditorState, markdown_editor};
use crate::model::PaletteColor;
use crate::theme::*;

pub(crate) fn paint_field_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(medium(12.5))
            .color(mix(INK, MUTED, 0.25)),
    );
    ui.add_space(4.0);
}

pub(crate) fn styled_field(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> Response) -> Response {
    let frame = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(10, 8));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui)
    });
    let response = inner.inner;
    if response.has_focus() {
        let rect = inner.response.rect;
        ui.painter()
            .rect_stroke(rect, 8.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
    }
    response
}

pub(crate) fn card_form(
    ui: &mut Ui,
    title: &mut String,
    description: &mut String,
    editor: &mut MarkdownEditorState,
    color: &mut PaletteColor,
    focus_title: &mut bool,
) {
    paint_field_label(ui, "Title");
    let response = styled_field(ui, |ui| {
        ui.add(
            TextEdit::singleline(title)
                .frame(Frame::NONE)
                .hint_text("Card title")
                .font(regular(14.0))
                .text_color(INK)
                .desired_width(f32::INFINITY)
                .margin(Margin::ZERO),
        )
    });
    if *focus_title {
        response.request_focus();
        *focus_title = false;
    }

    ui.add_space(12.0);
    paint_field_label(ui, "Description");
    markdown_editor(ui, description, editor);

    ui.add_space(12.0);
    paint_field_label(ui, "Color");
    color_picker(ui, color);
}

pub(crate) fn color_picker(ui: &mut Ui, color: &mut PaletteColor) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        for option in PaletteColor::ALL {
            let selected = *color == option;
            let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
            let response = response
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(option.label());
            let hover =
                ui.ctx()
                    .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.1);
            let painter = ui.painter_at(rect);
            if selected {
                painter.circle_stroke(rect.center(), 15.5, Stroke::new(2.0, INK));
            } else if hover > 0.0 {
                painter.circle_stroke(
                    rect.center(),
                    15.0,
                    Stroke::new(1.5, alpha(option.accent(), (hover * 170.0) as u8)),
                );
            }
            if option == PaletteColor::Slate {
                painter.circle_filled(rect.center(), 12.0, CARD);
                painter.circle_stroke(rect.center(), 12.0, Stroke::new(1.5, BORDER_STRONG));
            } else {
                painter.circle_filled(rect.center(), 12.0, option.accent());
            }
            if selected {
                let check_color = if option == PaletteColor::Slate {
                    ACCENT_TEXT
                } else {
                    Color32::WHITE
                };
                paint_check(
                    &painter,
                    rect.center() + vec2(0.0, 0.2),
                    12.5,
                    check_color,
                    2.0,
                );
            }
            if response.clicked() {
                *color = option;
            }
        }
    });
}
