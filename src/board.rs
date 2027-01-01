use eframe::egui::scroll_area::{DragScroll, ScrollSource};
use eframe::egui::{
    Align, CursorIcon, DragAndDrop, Frame, Layout, Margin, Rect, ScrollArea, Stroke, StrokeKind,
    Ui, UiBuilder, vec2,
};
use eframe::epaint::Shadow;

use crate::add_list::render_add_list;
use crate::background;
use crate::board_chrome::render_empty_state;
use crate::list::render_list_contents;
use crate::model::*;
use crate::theme::*;

pub(crate) fn render_board(
    ui: &mut Ui,
    lists: &[List],
    background: Option<&Background>,
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    scroll_to_focus: bool,
) {
    let full = ui.max_rect();
    if let Some(bg) = background {
        background::paint_background(ui.painter(), full, bg);
    } else {
        ui.painter().rect_filled(full, 0.0, BG);
    }
    let inner_rect = full.shrink2(vec2(16.0, 16.0));
    ui.scope_builder(UiBuilder::new().max_rect(inner_rect), |ui| {
        render_board_inner(
            ui,
            inner_rect,
            lists,
            focus,
            actions,
            inline_edit,
            scroll_to_focus,
        );
    });
}

fn render_board_inner(
    ui: &mut Ui,
    viewport: Rect,
    lists: &[List],
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    scroll_to_focus: bool,
) {
    let available_h = ui.available_height().max(180.0);
    if lists.is_empty() {
        render_empty_state(ui, actions, available_h);
        return;
    }

    let ctx = ui.ctx().clone();
    let mut drop_targets: Vec<(ListId, Rect)> = Vec::new();
    let mut card_targets: Vec<CardDropTarget> = Vec::new();
    let column_height = available_h.max(180.0);
    let column_width = LIST_WIDTH;
    let gap = 16.0;

    ScrollArea::horizontal()
        .id_salt("board_h_scroll")
        .max_height(column_height)
        .min_scrolled_height(column_height)
        .auto_shrink([false, false])
        .scroll_source(ScrollSource {
            scroll_bar: true,
            drag: DragScroll::Always,
            mouse_wheel: true,
        })
        .on_drag_cursor(CursorIcon::Grabbing)
        .show(ui, |ui| {
            if DragAndDrop::payload::<CardDrag>(&ctx).is_some()
                && let Some(pos) = ctx.input(|i| i.pointer.interact_pos())
            {
                let edge = 68.0;
                if pos.x > viewport.right() - edge {
                    ui.scroll_with_delta(vec2(-14.0, 0.0));
                    ctx.request_repaint();
                } else if pos.x < viewport.left() + edge {
                    ui.scroll_with_delta(vec2(14.0, 0.0));
                    ctx.request_repaint();
                }
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (index, list) in lists.iter().enumerate() {
                    let prev = if index > 0 {
                        Some(lists[index - 1].id)
                    } else {
                        None
                    };
                    let next = if index + 1 < lists.len() {
                        Some(lists[index + 1].id)
                    } else {
                        None
                    };
                    let list_focused = focus.list == Some(list.id) && focus.card.is_none();

                    ui.allocate_ui_with_layout(
                        vec2(column_width, column_height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(column_width);
                            let shadow = if list_focused {
                                Shadow {
                                    offset: [0, 4],
                                    blur: 18,
                                    spread: 0,
                                    color: alpha(ACCENT, 28),
                                }
                            } else {
                                Shadow::NONE
                            };
                            let frame = Frame::new()
                                .fill(FIELD_SOFT)
                                .stroke(if list_focused {
                                    Stroke::new(1.5, ACCENT)
                                } else {
                                    Stroke::NONE
                                })
                                .corner_radius(8)
                                .inner_margin(Margin::same(12))
                                .shadow(shadow);
                            let frame_response = frame.show(ui, |ui| {
                                ui.set_width(column_width - 24.0);
                                render_list_contents(
                                    ui,
                                    list,
                                    focus,
                                    actions,
                                    inline_edit,
                                    prev,
                                    next,
                                    scroll_to_focus,
                                    (column_height - 24.0).max(100.0),
                                    &mut card_targets,
                                );
                            });
                            let rect = frame_response.response.rect;
                            drop_targets.push((list.id, rect));
                            if scroll_to_focus
                                && focus.list == Some(list.id)
                                && focus.card.is_none()
                            {
                                ui.scroll_to_rect(rect, Some(Align::Center));
                            }
                        },
                    );
                }
                render_add_list(ui, column_width, inline_edit, actions);
            });
        });

    if let Some(payload) = DragAndDrop::payload::<CardDrag>(&ctx) {
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        if let Some(pos) = pointer {
            let over_self = card_targets
                .iter()
                .any(|(_, card_id, rect)| *card_id == payload.card && rect.contains(pos));
            if !over_self {
                if let Some((_, before_card, rect)) = card_targets
                    .iter()
                    .find(|(_, card_id, rect)| *card_id != payload.card && rect.contains(pos))
                {
                    let painter = ui.painter();
                    painter.rect_stroke(
                        rect.expand(2.0),
                        10.0,
                        Stroke::new(2.5, ACCENT),
                        StrokeKind::Outside,
                    );
                    let _ = before_card;
                } else if let Some((_, rect)) =
                    drop_targets.iter().find(|(_, rect)| rect.contains(pos))
                {
                    let painter = ui.painter();
                    painter.add(
                        Shadow {
                            offset: [0, 6],
                            blur: 24,
                            spread: 0,
                            color: alpha(ACCENT, 70),
                        }
                        .as_shape(*rect, 8.0),
                    );
                    painter.rect_stroke(
                        rect.expand(2.0),
                        10.0,
                        Stroke::new(3.0, ACCENT),
                        StrokeKind::Outside,
                    );
                }
            } else {
                let _ = pos;
            }
        }

        if ctx.input(|i| i.pointer.any_released()) {
            if let Some(pos) = pointer {
                let over_self = card_targets
                    .iter()
                    .any(|(_, card_id, rect)| *card_id == payload.card && rect.contains(pos));
                if !over_self {
                    if let Some((target_list, before_card, _)) = card_targets
                        .iter()
                        .find(|(_, card_id, rect)| *card_id != payload.card && rect.contains(pos))
                    {
                        actions.push(UiAction::MoveCardBefore {
                            card: payload.card,
                            to_list: *target_list,
                            before: Some(*before_card),
                        });
                    } else if let Some((target_list, _)) =
                        drop_targets.iter().find(|(_, rect)| rect.contains(pos))
                    {
                        actions.push(UiAction::MoveCardBefore {
                            card: payload.card,
                            to_list: *target_list,
                            before: None,
                        });
                    }
                }
            }
            let _ = DragAndDrop::take_payload::<CardDrag>(&ctx);
        }
    }
}
