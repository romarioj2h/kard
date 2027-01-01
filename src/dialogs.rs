use eframe::egui::{
    self, Align, Context, Frame, Id, Key, Layout, Margin, Modifiers, RichText, ScrollArea, Sense,
    Stroke, TextEdit, Ui, pos2, vec2,
};

use crate::dialog_form::{card_form, color_picker, paint_field_label, styled_field};
use crate::model::*;
use crate::theme::*;
use crate::widgets::{danger_soft_button, pill_button};

pub(crate) fn show_dialog(ctx: &Context, dialog: &mut Dialog) -> DialogResult {
    let mut result = DialogResult::Keep;
    let edit_mode = matches!(dialog, Dialog::EditCard { .. } | Dialog::EditList { .. });
    let save_label = match dialog {
        Dialog::NewList { .. } => "Create list",
        Dialog::EditList { .. } => "Save changes",
        Dialog::NewCard { .. } => "Create card",
        Dialog::EditCard { .. } => "Save changes",
    };
    let archive_card = match dialog {
        Dialog::EditCard { card, .. } => Some(*card),
        _ => None,
    };
    let viewport = ctx.content_rect();
    let modal_width = (viewport.width() - 48.0).clamp(320.0, 672.0);
    let max_body_height = (viewport.height() * 0.82 - 170.0).max(150.0);
    let modal_id = Id::new("item_dialog");

    let modal = egui::Modal::new(modal_id)
        .frame(
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(12)
                .inner_margin(Margin::same(24))
                .shadow(soft_shadow(36)),
        )
        .show(ctx, |ui| {
            ui.set_width(modal_width);
            dialog_heading(ui, &dialog_title(dialog));
            ui.add_space(12.0);
            ScrollArea::vertical()
                .id_salt("dialog_scroll_body")
                .max_height(max_body_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    show_dialog_body(ui, dialog);
                    ui.add_space(4.0);
                });
            ui.add_space(14.0);
            let (line_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().line_segment(
                [
                    pos2(line_rect.left(), line_rect.center().y),
                    pos2(line_rect.right(), line_rect.center().y),
                ],
                Stroke::new(1.0, HAIRLINE),
            );
            ui.add_space(12.0);
            show_dialog_footer(
                ui,
                &mut result,
                save_label,
                edit_mode,
                archive_card.is_some(),
            );
        });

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

fn dialog_title(dialog: &Dialog) -> String {
    match dialog {
        Dialog::NewList { .. } => "Create a list".to_owned(),
        Dialog::EditList { .. } => "Edit list".to_owned(),
        Dialog::NewCard { .. } => "Create a card".to_owned(),
        Dialog::EditCard { .. } => "Edit card".to_owned(),
    }
}

pub(crate) fn show_dialog_body(ui: &mut Ui, dialog: &mut Dialog) {
    match dialog {
        Dialog::NewList {
            title,
            color,
            focus_title,
        }
        | Dialog::EditList {
            title,
            color,
            focus_title,
            ..
        } => {
            paint_field_label(ui, "Title");
            let response = styled_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(title)
                        .frame(Frame::NONE)
                        .hint_text("List title")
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
            ui.add_space(14.0);
            paint_field_label(ui, "Color");
            color_picker(ui, color);
        }
        Dialog::NewCard {
            title,
            description,
            editor,
            color,
            focus_title,
            ..
        }
        | Dialog::EditCard {
            title,
            description,
            editor,
            color,
            focus_title,
            ..
        } => {
            card_form(ui, title, description, editor, color, focus_title);
        }
    }
}

pub(crate) fn show_dialog_footer(
    ui: &mut Ui,
    result: &mut DialogResult,
    save_label: &str,
    edit_mode: bool,
    has_archive: bool,
) {
    ui.horizontal(|ui| {
        if has_archive {
            let (archive_rect, _) = ui.allocate_exact_size(vec2(104.0, 38.0), Sense::hover());
            if danger_soft_button(
                ui,
                ui.make_persistent_id("dialog_archive"),
                archive_rect,
                "Archive",
                true,
            ) {
                *result = DialogResult::Archive;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (save_rect, _) = ui.allocate_exact_size(vec2(132.0, 38.0), Sense::hover());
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
    let _ = edit_mode;
    if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
        *result = DialogResult::Save;
    }
}

pub(crate) fn dialog_heading(ui: &mut Ui, title: &str) {
    ui.horizontal(|ui| {
        let (dot_rect, _) = ui.allocate_exact_size(vec2(4.0, 22.0), Sense::hover());
        ui.painter().rect_filled(dot_rect, 2.0, ACCENT);
        ui.add_space(2.0);
        ui.label(RichText::new(title).font(semibold(18.0)).color(INK));
    });
}
