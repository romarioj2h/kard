use eframe::egui::{
    Align2, Color32, CursorIcon, Frame, Margin, Response, Sense, Stroke, StrokeKind, TextEdit, Ui,
    pos2, vec2,
};

use crate::board_chrome::paint_tracked;
use crate::markdown::{MarkdownEditorState, markdown_editor};
use crate::model::PaletteColor;
use crate::theme::*;

pub(crate) fn paint_field_label(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
    paint_tracked(
        &ui.painter_at(rect),
        Align2::LEFT_CENTER,
        pos2(rect.left(), rect.center().y),
        text,
        semibold(9.5),
        MUTED,
        1.3,
    );
    ui.add_space(4.0);
}

pub(crate) fn styled_field(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> Response) -> Response {
    let frame = Frame::new()
        .fill(Color32::from_rgb(0xFB, 0xF9, 0xF6))
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(12, 8));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui)
    });
    let response = inner.inner;
    if response.has_focus() {
        let rect = inner.response.rect;
        ui.painter().rect_stroke(
            rect.expand(3.0),
            15.0,
            Stroke::new(3.0, alpha(ACCENT, 26)),
            StrokeKind::Outside,
        );
        ui.painter()
            .rect_stroke(rect, 12.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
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
    ui.add_space(14.0);
    paint_field_label(ui, "TITLE");
    let response = styled_field(ui, |ui| {
        ui.add(
            TextEdit::singleline(title)
                .frame(Frame::NONE)
                .hint_text("Card title")
                .font(regular(14.5))
                .text_color(INK)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(0, 3)),
        )
    });
    if *focus_title {
        response.request_focus();
        *focus_title = false;
    }

    ui.add_space(12.0);
    paint_field_label(ui, "DESCRIPTION · MARKDOWN");
    markdown_editor(ui, description, editor);

    ui.add_space(12.0);
    paint_field_label(ui, &format!("COLOR · {}", color.label().to_uppercase()));
    color_picker(ui, color);
}

pub(crate) fn color_picker(ui: &mut Ui, color: &mut PaletteColor) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for option in PaletteColor::ALL {
            let selected = *color == option;
            let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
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
            painter.circle_filled(rect.center(), 11.5, option.accent());
            if selected {
                paint_check(&painter, rect.center() + vec2(0.0, 0.2), 12.5, WHITE, 2.0);
            }
            if response.clicked() {
                *color = option;
            }
        }
    });
}
