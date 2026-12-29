use eframe::egui::{
    self, Align, Context, Frame, Id, Key, Layout, Margin, Modifiers, RichText, ScrollArea, Sense,
    Stroke, TextEdit, Ui, pos2, vec2,
};

use crate::dialog_form::{card_form, color_picker, paint_field_label, styled_field};
use crate::model::*;
use crate::theme::*;
use crate::widgets::pill_button;

pub(crate) fn show_dialog(ctx: &Context, dialog: &mut Dialog) -> DialogResult {
    let mut result = DialogResult::Keep;
    let edit_mode = matches!(dialog, Dialog::EditCard { .. } | Dialog::EditList { .. });
    let is_card_dialog = matches!(dialog, Dialog::NewCard { .. } | Dialog::EditCard { .. });
    let save_label = match dialog {
        Dialog::NewList { .. } => "Create list",
        Dialog::EditList { .. } => "Save changes",
        Dialog::NewCard { .. } => "Create card",
        Dialog::EditCard { .. } => "Save changes",
    };
    let viewport = ctx.content_rect();
    let modal_id = Id::new("item_dialog");

    let modal = if is_card_dialog {
        let content_width = (viewport.width() - 48.0).max(320.0);
        let content_height = (viewport.height() - 48.0).max(200.0);
        egui::Modal::new(modal_id)
            .area(egui::Modal::default_area(modal_id).default_size(viewport.size()))
            .frame(Frame::new().fill(CARD).inner_margin(Margin::same(24)))
            .show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    vec2(content_width, content_height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(content_width);
                        let footer_height = 88.0;
                        let body_height = (content_height - footer_height).max(120.0);
                        ScrollArea::vertical()
                            .id_salt("dialog_scroll_body")
                            .max_height(body_height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                show_dialog_content(ui, dialog);
                                ui.add_space(12.0);
                            });
                        ui.add_space(6.0);
                        let (line_rect, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                pos2(line_rect.left(), line_rect.center().y),
                                pos2(line_rect.right(), line_rect.center().y),
                            ],
                            Stroke::new(1.0, HAIRLINE),
                        );
                        ui.add_space(6.0);
                        show_dialog_footer(ui, &mut result, save_label, edit_mode);
                    },
                );
            })
    } else {
        let max_content_height = (viewport.height() - 80.0).max(240.0);
        egui::Modal::new(modal_id)
            .area(
                egui::Modal::default_area(modal_id)
                    .default_size(vec2(520.0 + 48.0, max_content_height + 48.0)),
            )
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(18)
                    .inner_margin(Margin::same(24))
                    .shadow(soft_shadow(38)),
            )
            .show(ctx, |ui| {
                ui.set_width(520.0);
                ScrollArea::vertical()
                    .max_height(max_content_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        show_dialog_content(ui, dialog);
                        ui.add_space(20.0);
                        show_dialog_footer(ui, &mut result, save_label, edit_mode);
                    });
            })
    };

    if result == DialogResult::Keep {
        let escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if escape {
            result = if edit_mode {
                DialogResult::Save
            } else {
                DialogResult::Cancel
            };
        } else if modal.should_close() {
            result = DialogResult::Cancel;
        }
    }
    result
}

pub(crate) fn show_dialog_content(ui: &mut Ui, dialog: &mut Dialog) {
    match dialog {
        Dialog::NewList {
            title,
            color,
            focus_title,
        } => {
            dialog_heading(ui, "NEW LIST", "Create a list");
            ui.add_space(14.0);
            paint_field_label(ui, "TITLE");
            let response = styled_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(title)
                        .frame(Frame::NONE)
                        .hint_text("List title")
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
            ui.add_space(14.0);
            paint_field_label(ui, &format!("COLOR · {}", color.label().to_uppercase()));
            color_picker(ui, color);
        }
        Dialog::EditList {
            title,
            color,
            focus_title,
            ..
        } => {
            dialog_heading(ui, "LIST", "Edit list");
            ui.add_space(14.0);
            paint_field_label(ui, "TITLE");
            let response = styled_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(title)
                        .frame(Frame::NONE)
                        .hint_text("List title")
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
            ui.add_space(14.0);
            paint_field_label(ui, &format!("COLOR · {}", color.label().to_uppercase()));
            color_picker(ui, color);
        }
        Dialog::NewCard {
            title,
            description,
            editor,
            color,
            focus_title,
            ..
        } => {
            dialog_heading(ui, "NEW CARD", "Create a card");
            card_form(ui, title, description, editor, color, focus_title);
        }
        Dialog::EditCard {
            title,
            description,
            editor,
            color,
            focus_title,
            ..
        } => {
            dialog_heading(ui, "CARD", "Edit card");
            card_form(ui, title, description, editor, color, focus_title);
        }
    }
}

pub(crate) fn show_dialog_footer(
    ui: &mut Ui,
    result: &mut DialogResult,
    save_label: &str,
    edit_mode: bool,
) {
    dialog_buttons(ui, result, save_label);
    if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
        *result = DialogResult::Save;
    }
    ui.add_space(10.0);
    ui.label(
        RichText::new(if edit_mode {
            "Ctrl+Enter or Esc saves"
        } else {
            "Ctrl+Enter saves  ·  Esc cancels"
        })
        .font(regular(11.5))
        .color(FAINT),
    );
}

pub(crate) fn dialog_heading(ui: &mut Ui, overline: &str, title: &str) {
    ui.label(
        RichText::new(overline)
            .font(semibold(10.0))
            .color(ACCENT_TEXT),
    );
    ui.label(RichText::new(title).font(bold(24.0)).color(INK));
}

pub(crate) fn dialog_buttons(ui: &mut Ui, result: &mut DialogResult, save_label: &str) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (save_rect, _) = ui.allocate_exact_size(vec2(128.0, 38.0), Sense::hover());
            if pill_button(
                ui,
                ui.make_persistent_id("dialog_save"),
                save_rect,
                save_label,
                true,
                true,
            ) {
                *result = DialogResult::Save;
            }
            ui.add_space(6.0);
            let (cancel_rect, _) = ui.allocate_exact_size(vec2(88.0, 38.0), Sense::hover());
            if pill_button(
                ui,
                ui.make_persistent_id("dialog_cancel"),
                cancel_rect,
                "Cancel",
                false,
                true,
            ) {
                *result = DialogResult::Cancel;
            }
        });
    });
}
