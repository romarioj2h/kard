use eframe::egui::{
    Align, Align2, Button, Color32, CursorIcon, Frame, Id, Key, Label, LayerId, Margin, Modifiers,
    Order, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2,
};
use eframe::epaint::Shadow;

use crate::model::*;
use crate::theme::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_card(
    ui: &mut Ui,
    card: &Card,
    list: &List,
    prev: Option<ListId>,
    next: Option<ListId>,
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    scroll_to_focus: bool,
) {
    let focused = focus.card == Some(card.id);
    let editing = matches!(
        inline_edit,
        Some(InlineEdit::CardTitle { card: id, .. }) if *id == card.id
    );

    let stroke_color = if focused || editing {
        ACCENT
    } else {
        card.color.border()
    };
    let stroke_width = if focused || editing { 1.5 } else { 1.0 };
    let shadow = if focused {
        Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: alpha(ACCENT, 36),
        }
    } else {
        soft_shadow(12)
    };

    let frame = Frame::new()
        .fill(card.color.card_bg())
        .stroke(Stroke::new(stroke_width, stroke_color))
        .corner_radius(12)
        .inner_margin(Margin {
            left: 15,
            right: 12,
            top: 10,
            bottom: 10,
        })
        .shadow(shadow);

    if editing {
        let frame_response = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(InlineEdit::CardTitle { text, focus, .. }) = inline_edit.as_mut() {
                let response = ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .font(semibold(14.5))
                        .text_color(INK)
                        .margin(Margin::symmetric(0, 3)),
                );
                if *focus {
                    response.request_focus();
                    *focus = false;
                }
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if escape || response.lost_focus() {
                    let value = text.clone();
                    *inline_edit = None;
                    actions.push(UiAction::CommitInlineCardTitle {
                        card: card.id,
                        text: value,
                    });
                }
            }
        });
        let rect = frame_response.response.rect;
        paint_card_accent(ui, rect, card.color.accent());
        if focused {
            ui.painter().rect_stroke(
                rect.expand(3.0),
                15.0,
                Stroke::new(3.0, alpha(ACCENT, 26)),
                StrokeKind::Outside,
            );
        }
        if scroll_to_focus && focused {
            ui.scroll_to_rect(rect, Some(Align::Center));
        }
        return;
    }

    let scope_response = ui.scope(|ui| {
        let frame_response = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(RichText::new(&card.title).font(semibold(14.5)).color(INK)).wrap());
        });
        paint_card_accent(ui, frame_response.response.rect, card.color.accent());
    });

    let card_rect = scope_response.response.rect;
    let id = Id::new(("card", card.id.0));
    let response = ui
        .interact(card_rect, id, Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.dnd_set_drag_payload(CardDrag {
        card: card.id,
        from_list: list.id,
    });

    if focused {
        ui.painter().rect_stroke(
            card_rect.expand(3.0),
            15.0,
            Stroke::new(3.0, alpha(ACCENT, 26)),
            StrokeKind::Outside,
        );
    }
    let hover = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() && !focused,
        0.12,
    );
    if hover > 0.0 {
        ui.painter().rect_stroke(
            card_rect,
            12.0,
            Stroke::new(
                1.0,
                alpha(
                    mix(card.color.accent(), ACCENT, 0.25),
                    (hover * 150.0) as u8,
                ),
            ),
            StrokeKind::Inside,
        );
    }

    if scroll_to_focus && focused {
        ui.scroll_to_rect(card_rect, Some(Align::Center));
    }

    if response.clicked() {
        actions.push(UiAction::OpenEditCard(card.id));
    }

    if response.dragged() {
        paint_drag_ghost(ui, card);
    }

    response.context_menu(|ui| {
        ui.set_min_width(212.0);
        if ui.button("Edit").clicked() {
            actions.push(UiAction::OpenEditCard(card.id));
            ui.close();
        }
        if ui.button("Edit title").clicked() {
            actions.push(UiAction::OpenEditCardTitle(card.id));
            ui.close();
        }
        ui.separator();
        ui.label(RichText::new("COLOR").font(semibold(9.5)).color(MUTED));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for option in PaletteColor::ALL {
                let selected = card.color == option;
                let (rect, response) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                let response = response
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(option.label());
                let hover = ui.ctx().animate_bool_with_time(
                    response.id.with("hover"),
                    response.hovered(),
                    0.1,
                );
                let painter = ui.painter_at(rect);
                if selected {
                    painter.circle_stroke(rect.center(), 9.2, Stroke::new(1.8, INK));
                } else if hover > 0.0 {
                    painter.circle_stroke(
                        rect.center(),
                        9.0,
                        Stroke::new(1.2, alpha(option.accent(), (hover * 180.0) as u8)),
                    );
                }
                painter.circle_filled(rect.center(), 6.8, option.accent());
                if selected {
                    paint_check(&painter, rect.center() + vec2(0.0, 0.1), 8.0, WHITE, 1.5);
                }
                if response.clicked() {
                    actions.push(UiAction::SetCardColor {
                        card: card.id,
                        color: option,
                    });
                    ui.close();
                }
            }
        });
        ui.separator();
        let left_btn = ui.add_enabled(prev.is_some(), Button::new("Move left"));
        if left_btn.clicked() {
            if let Some(prev) = prev {
                actions.push(UiAction::MoveCardToList {
                    card: card.id,
                    to_list: prev,
                });
            }
            ui.close();
        }
        let right_btn = ui.add_enabled(next.is_some(), Button::new("Move right"));
        if right_btn.clicked() {
            if let Some(next) = next {
                actions.push(UiAction::MoveCardToList {
                    card: card.id,
                    to_list: next,
                });
            }
            ui.close();
        }
        ui.separator();
        if ui.button("Archive").clicked() {
            actions.push(UiAction::ArchiveCard(card.id));
            ui.close();
        }
        if ui.button("Delete").clicked() {
            actions.push(UiAction::DeleteCard(card.id));
            ui.close();
        }
    });
}

pub(crate) fn paint_card_accent(ui: &Ui, rect: Rect, color: Color32) {
    let strip = Rect::from_min_size(
        rect.min + vec2(4.0, 10.0),
        vec2(3.0, (rect.height() - 20.0).max(4.0)),
    );
    ui.painter().rect_filled(strip, 1.5, color);
}

pub(crate) fn paint_drag_ghost(ui: &Ui, card: &Card) {
    let Some(pointer) = ui.ctx().input(|i| i.pointer.interact_pos()) else {
        return;
    };
    let painter = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Tooltip, Id::new("card_drag_ghost")));
    let size = vec2(248.0, 48.0);
    let rect = Rect::from_min_size(pointer + vec2(14.0, 14.0), size);
    painter.add(soft_shadow(30).as_shape(rect, 12.0));
    painter.rect(
        rect,
        12.0,
        card.color.card_bg(),
        Stroke::new(1.5, ACCENT),
        StrokeKind::Inside,
    );
    let accent = Rect::from_min_size(rect.min + vec2(4.0, 10.0), vec2(3.0, rect.height() - 20.0));
    painter.rect_filled(accent, 1.5, card.color.accent());

    let mut title = card.title.clone();
    if title.chars().count() > 30 {
        title = title.chars().take(29).collect::<String>() + "…";
    }
    painter.text(
        rect.left_center() + vec2(16.0, 0.0),
        Align2::LEFT_CENTER,
        title,
        semibold(14.0),
        INK,
    );
}
