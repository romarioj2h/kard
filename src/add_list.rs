use eframe::egui::{
    self, Align2, CursorIcon, Frame, Key, Margin, Modifiers, Sense, Stroke, TextEdit, Ui, pos2,
    vec2,
};

use crate::model::*;
use crate::theme::*;
use crate::widgets::pill_button;

pub(crate) fn render_add_list(
    ui: &mut Ui,
    column_width: f32,
    inline_edit: &mut Option<InlineEdit>,
    actions: &mut Vec<UiAction>,
) {
    let editing = matches!(inline_edit, Some(InlineEdit::NewList { .. }));
    if !editing {
        let (rect, response) = ui.allocate_exact_size(vec2(column_width, 48.0), Sense::click());
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let hover =
            ui.ctx()
                .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.1);
        let painter = ui.painter_at(rect);
        let fill = mix(FIELD_SOFT, BORDER, hover);
        painter.rect_filled(rect, 8.0, fill);
        let color = mix(MUTED, INK, hover);
        paint_plus(
            &painter,
            pos2(rect.left() + 18.0, rect.center().y),
            11.0,
            color,
            1.6,
        );
        painter.text(
            pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            "Add another list",
            medium(13.5),
            color,
        );
        if response.clicked() {
            actions.push(UiAction::OpenNewListInline);
        }
        return;
    }

    let frame = Frame::new()
        .fill(FIELD_SOFT)
        .corner_radius(8)
        .inner_margin(Margin::same(12));
    frame.show(ui, |ui| {
        ui.set_width(column_width - 24.0);
        let mut commit = false;
        let mut cancel = false;
        let mut value = String::new();
        {
            if let Some(InlineEdit::NewList { text, focus }) = inline_edit.as_mut() {
                let field = Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER_STRONG))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(10, 7));
                let field_response = field.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        TextEdit::singleline(text)
                            .frame(Frame::NONE)
                            .hint_text("Enter list title...")
                            .font(regular(14.0))
                            .text_color(INK)
                            .desired_width(f32::INFINITY)
                            .margin(Margin::ZERO),
                    )
                });
                let response = field_response.inner;
                if *focus {
                    response.request_focus();
                    *focus = false;
                }
                if response.has_focus() {
                    ui.painter().rect_stroke(
                        field_response.response.rect,
                        6.0,
                        Stroke::new(1.5, ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (add_rect, _) = ui.allocate_exact_size(vec2(78.0, 30.0), Sense::hover());
                    if pill_button(
                        ui,
                        ui.make_persistent_id("inline_add_list_btn"),
                        add_rect,
                        "Add List",
                        true,
                        !text.trim().is_empty(),
                    ) {
                        commit = true;
                        value = text.clone();
                    }
                    let (cancel_rect, _) = ui.allocate_exact_size(vec2(64.0, 30.0), Sense::hover());
                    if pill_button(
                        ui,
                        ui.make_persistent_id("inline_cancel_list_btn"),
                        cancel_rect,
                        "Cancel",
                        false,
                        true,
                    ) {
                        cancel = true;
                    }
                });
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                if escape {
                    cancel = true;
                } else if enter {
                    commit = true;
                    value = text.clone();
                } else if response.lost_focus() && !commit && !cancel {
                    commit = true;
                    value = text.clone();
                }
            }
        }
        if cancel || commit {
            *inline_edit = None;
            if commit {
                let trimmed = value.trim().to_owned();
                if !trimmed.is_empty() {
                    actions.push(UiAction::CreateListInline { title: trimmed });
                }
            }
        }
    });
}
