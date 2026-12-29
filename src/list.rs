use eframe::egui::{
    Align, Align2, Color32, Frame, Key, Label, Layout, Margin, Modifiers, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2,
};
use eframe::epaint::Shadow;

use crate::card::{paint_card_accent, render_card};
use crate::model::*;
use crate::theme::*;
use crate::widgets::{IconKind, icon_button, soft_add_button};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_list_contents(
    ui: &mut Ui,
    list: &List,
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    prev: Option<ListId>,
    next: Option<ListId>,
    scroll_to_focus: bool,
    inner_height: f32,
) {
    let editing_title = matches!(
        inline_edit,
        Some(InlineEdit::ListTitle { list: id, .. }) if *id == list.id
    );

    // Colored top bar gives each list its identity without heavy saturation.
    let (bar_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
    ui.painter().rect_filled(bar_rect, 2.0, list.color.accent());
    ui.add_space(8.0);

    if editing_title {
        let frame = Frame::new()
            .fill(FIELD_SOFT)
            .stroke(Stroke::new(1.0, ACCENT))
            .corner_radius(10)
            .inner_margin(Margin::symmetric(10, 4));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(InlineEdit::ListTitle { text, focus, .. }) = inline_edit.as_mut() {
                let response = ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .font(medium(15.5))
                        .text_color(INK)
                        .margin(Margin::symmetric(2, 2)),
                );
                if *focus {
                    response.request_focus();
                    *focus = false;
                }
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if escape || response.lost_focus() {
                    let value = text.clone();
                    *inline_edit = None;
                    actions.push(UiAction::CommitInlineListTitle {
                        list: list.id,
                        text: value,
                    });
                }
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter()
                .circle_filled(dot_rect.center(), 5.0, list.color.accent());

            let title_response = ui.add(
                Label::new(RichText::new(&list.title).font(semibold(16.0)).color(INK))
                    .sense(Sense::click())
                    .truncate(),
            );
            if title_response.clicked() {
                actions.push(UiAction::SetFocus {
                    list: list.id,
                    card: None,
                });
            }
            title_response.context_menu(|ui| {
                ui.set_min_width(156.0);
                if ui.button("Edit list").clicked() {
                    actions.push(UiAction::OpenEditList(list.id));
                    ui.close();
                }
                if ui.button("Edit title").clicked() {
                    actions.push(UiAction::OpenEditListTitle(list.id));
                    ui.close();
                }
                if ui.button("Add card").clicked() {
                    actions.push(UiAction::OpenNewCard(list.id));
                    ui.close();
                }
                ui.separator();
                if ui.button("Delete list").clicked() {
                    actions.push(UiAction::DeleteList(list.id));
                    ui.close();
                }
            });

            let count_galley =
                ui.painter()
                    .layout_no_wrap(list.cards.len().to_string(), semibold(10.5), MUTED);
            let badge_w = (count_galley.size().x + 16.0).max(24.0);
            let (badge_rect, _) = ui.allocate_exact_size(vec2(badge_w, 20.0), Sense::hover());
            ui.painter().rect_filled(badge_rect, 10.0, FIELD_SOFT);
            ui.painter().galley(
                pos2(
                    badge_rect.center().x - count_galley.size().x * 0.5,
                    badge_rect.center().y - count_galley.size().y * 0.5,
                ),
                count_galley,
                MUTED,
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_button(
                    ui,
                    ui.make_persistent_id(("delete_list", list.id.0)),
                    IconKind::Trash,
                    "Delete this list",
                ) {
                    actions.push(UiAction::DeleteList(list.id));
                }
                if icon_button(
                    ui,
                    ui.make_persistent_id(("edit_list", list.id.0)),
                    IconKind::Pencil,
                    "Edit list title and color",
                ) {
                    actions.push(UiAction::OpenEditList(list.id));
                }
            });
        });
    }

    ui.add_space(8.0);
    let (line_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(line_rect.left(), line_rect.center().y),
            pos2(line_rect.right(), line_rect.center().y),
        ],
        Stroke::new(1.0, HAIRLINE),
    );
    ui.add_space(8.0);

    let body_rect = ui.available_rect_before_wrap();
    let body_response = ui
        .interact(
            body_rect,
            ui.make_persistent_id(("list_body", list.id.0)),
            Sense::click(),
        )
        .on_hover_text("Double-click to add a card");
    if body_response.double_clicked() && inline_edit.is_none() {
        actions.push(UiAction::OpenNewCardInline(list.id));
    }

    let creating_here = matches!(
        inline_edit,
        Some(InlineEdit::NewCard { list: id, .. }) if *id == list.id
    );
    let cards_max_h = (inner_height - 58.0 - 42.0).max(72.0);
    ScrollArea::vertical()
        .id_salt(("cards_scroll", list.id.0))
        .max_height(cards_max_h)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if list.cards.is_empty() && !creating_here {
                render_empty_list_placeholder(ui);
            }
            for card in &list.cards {
                render_card(
                    ui,
                    card,
                    list,
                    prev,
                    next,
                    focus,
                    actions,
                    inline_edit,
                    scroll_to_focus,
                );
                ui.add_space(8.0);
            }
            if creating_here {
                render_inline_new_card(ui, list.id, inline_edit, actions);
            }
        });

    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
        if soft_add_button(
            ui,
            ui.make_persistent_id(("add_card", list.id.0)),
            "Add card",
        ) {
            actions.push(UiAction::OpenNewCard(list.id));
        }
    });
}

pub(crate) fn render_empty_list_placeholder(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 96.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        12.0,
        Color32::from_rgb(0xFB, 0xF8, 0xF3),
        Stroke::new(1.0, HAIRLINE),
        StrokeKind::Inside,
    );
    painter.text(
        pos2(rect.center().x, rect.center().y - 8.0),
        Align2::CENTER_CENTER,
        "Double-click to add a card",
        medium(12.5),
        MUTED,
    );
    painter.text(
        pos2(rect.center().x, rect.center().y + 11.0),
        Align2::CENTER_CENTER,
        "or drag a card here",
        regular(11.0),
        FAINT,
    );
}

pub(crate) fn render_inline_new_card(
    ui: &mut Ui,
    list_id: ListId,
    inline_edit: &mut Option<InlineEdit>,
    actions: &mut Vec<UiAction>,
) {
    let frame = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.5, ACCENT))
        .corner_radius(12)
        .inner_margin(Margin {
            left: 15,
            right: 12,
            top: 10,
            bottom: 10,
        })
        .shadow(Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: alpha(ACCENT, 36),
        });
    let mut requested_scroll = false;
    let frame_response = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        if let Some(InlineEdit::NewCard { text, focus, .. }) = inline_edit.as_mut() {
            let response = ui.add(
                TextEdit::singleline(text)
                    .frame(Frame::NONE)
                    .hint_text("Card title…")
                    .desired_width(f32::INFINITY)
                    .font(semibold(14.5))
                    .text_color(INK)
                    .margin(Margin::symmetric(0, 3)),
            );
            if *focus {
                response.request_focus();
                *focus = false;
                requested_scroll = true;
            }
            let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            if escape {
                *inline_edit = None;
            } else if enter || response.lost_focus() {
                let value = text.trim().to_owned();
                *inline_edit = None;
                if !value.is_empty() {
                    actions.push(UiAction::CreateCardInline {
                        list: list_id,
                        title: value,
                    });
                }
            }
        }
    });
    let rect = frame_response.response.rect;
    paint_card_accent(ui, rect, PaletteColor::Slate.accent());
    if requested_scroll {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
}
