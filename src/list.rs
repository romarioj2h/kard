use eframe::egui::{
    self, Align, Align2, Frame, Key, Label, Layout, Margin, Modifiers, RichText, ScrollArea, Sense,
    Stroke, TextEdit, Ui, pos2, vec2,
};
use eframe::epaint::Shadow;

use crate::card::render_card;
use crate::model::*;
use crate::theme::*;
use crate::widgets::{IconKind, icon_button, pill_button, soft_add_button};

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
    card_targets: &mut Vec<CardDropTarget>,
) {
    let editing_title = matches!(
        inline_edit,
        Some(InlineEdit::ListTitle { list: id, .. }) if *id == list.id
    );

    if editing_title {
        let frame = Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.5, ACCENT))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 4));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(InlineEdit::ListTitle { text, focus, .. }) = inline_edit.as_mut() {
                let response = ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .font(semibold(14.5))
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
            ui.spacing_mut().item_spacing.x = 6.0;

            let (dot_rect, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
            ui.painter()
                .circle_filled(dot_rect.center(), 4.0, list.color.accent());

            let title_response = ui.add(
                Label::new(RichText::new(&list.title).font(semibold(14.5)).color(INK))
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

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if icon_button(
                    ui,
                    ui.make_persistent_id(("delete_list", list.id.0)),
                    IconKind::X,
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

    ui.add_space(6.0);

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
    let cards_max_h = (inner_height - 88.0).max(72.0);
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
                if let Some(rect) = render_card(
                    ui,
                    card,
                    list,
                    prev,
                    next,
                    focus,
                    actions,
                    inline_edit,
                    scroll_to_focus,
                ) {
                    card_targets.push((list.id, card.id, rect));
                }
                ui.add_space(8.0);
            }
            if creating_here {
                render_inline_new_card(ui, list.id, inline_edit, actions);
            }
        });

    ui.add_space(6.0);
    if soft_add_button(
        ui,
        ui.make_persistent_id(("add_card", list.id.0)),
        "Add a card",
    ) {
        actions.push(UiAction::OpenNewCard(list.id));
    }
}

pub(crate) fn render_empty_list_placeholder(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 72.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.text(
        pos2(rect.center().x, rect.center().y - 8.0),
        Align2::CENTER_CENTER,
        "No cards yet",
        medium(12.5),
        MUTED,
    );
    painter.text(
        pos2(rect.center().x, rect.center().y + 10.0),
        Align2::CENTER_CENTER,
        "Double-click to add a card",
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
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(8)
        .inner_margin(Margin::same(10))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 10,
            spread: 0,
            color: alpha(INK, 18),
        });
    let mut requested_scroll = false;
    let frame_response = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut commit = false;
        let mut cancel = false;
        let mut value = String::new();
        {
            if let Some(InlineEdit::NewCard { text, focus, .. }) = inline_edit.as_mut() {
                let field = Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER_STRONG))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(8, 6));
                let field_response = field.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        TextEdit::singleline(text)
                            .frame(Frame::NONE)
                            .hint_text("Enter card title...")
                            .desired_width(f32::INFINITY)
                            .font(regular(13.5))
                            .text_color(INK)
                            .margin(Margin::ZERO),
                    )
                });
                let response = field_response.inner;
                if *focus {
                    response.request_focus();
                    *focus = false;
                    requested_scroll = true;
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
                    let (add_rect, _) = ui.allocate_exact_size(vec2(80.0, 28.0), Sense::hover());
                    if pill_button(
                        ui,
                        ui.make_persistent_id("inline_add_card_btn"),
                        add_rect,
                        "Add Card",
                        true,
                        !text.trim().is_empty(),
                    ) {
                        commit = true;
                        value = text.clone();
                    }
                    let (cancel_rect, _) = ui.allocate_exact_size(vec2(60.0, 28.0), Sense::hover());
                    if pill_button(
                        ui,
                        ui.make_persistent_id("inline_cancel_card_btn"),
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
                    actions.push(UiAction::CreateCardInline {
                        list: list_id,
                        title: trimmed,
                    });
                }
            }
        }
    });
    let rect = frame_response.response.rect;
    if requested_scroll {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
}
