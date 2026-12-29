use eframe::egui::scroll_area::{DragScroll, ScrollSource};
use eframe::egui::{
    Align, Align2, CursorIcon, DragAndDrop, Frame, Layout, Margin, Rect, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, pos2, vec2,
};
use eframe::epaint::Shadow;

use crate::board_chrome::{
    paint_board_logo, paint_tracked, render_board_header, render_empty_state,
};
use crate::list::render_list_contents;
use crate::model::*;
use crate::theme::*;
use crate::widgets::{coral_button, pill_button};

pub(crate) fn render_main(
    ui: &mut Ui,
    lists: &[List],
    archive_count: usize,
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    scroll_to_focus: bool,
) {
    let width = ui.available_width();
    let header_h = 64.0;
    let (header_rect, _) = ui.allocate_exact_size(vec2(width, header_h), Sense::hover());
    let painter = ui.painter_at(header_rect);
    let left = header_rect.left() + CARD_INSET;

    paint_board_logo(&painter, pos2(left + 17.0, header_rect.top() + 32.0), 34.0);
    let text_left = left + 46.0;
    paint_tracked(
        &painter,
        Align2::LEFT_CENTER,
        pos2(text_left, header_rect.top() + 5.0),
        "KARD · YOUR WORKSPACE",
        semibold(9.0),
        ACCENT_TEXT,
        1.4,
    );
    painter.text(
        pos2(text_left, header_rect.top() + 13.0),
        Align2::LEFT_TOP,
        "All lists",
        bold(26.0),
        INK,
    );
    painter.text(
        pos2(text_left, header_rect.top() + 44.0),
        Align2::LEFT_TOP,
        "Everything in motion, on one calm canvas.",
        regular(12.5),
        MUTED,
    );

    let new_list_rect = Rect::from_min_size(
        pos2(
            header_rect.right() - CARD_INSET - 124.0,
            header_rect.top() + 15.0,
        ),
        vec2(124.0, 34.0),
    );
    let archive_rect = Rect::from_min_size(
        pos2(new_list_rect.left() - 10.0 - 116.0, new_list_rect.top()),
        vec2(116.0, 34.0),
    );
    let archive_label = if archive_count > 0 {
        format!("Archive ({archive_count})")
    } else {
        "Archive".to_owned()
    };
    if pill_button(
        ui,
        ui.make_persistent_id("archive_top"),
        archive_rect,
        &archive_label,
        false,
        true,
    ) {
        actions.push(UiAction::OpenArchive);
    }
    if coral_button(
        ui,
        ui.make_persistent_id("new_list_top"),
        new_list_rect,
        "New list",
        true,
    ) {
        actions.push(UiAction::OpenNewList);
    }

    ui.add_space(6.0);

    if lists.is_empty() {
        let board_height = (ui.available_height() - 4.0).max(180.0);
        render_empty_state(ui, actions, board_height);
        return;
    }

    render_board_header(ui, width, lists);
    ui.add_space(8.0);
    let board_height = (ui.available_height() - 4.0).max(180.0);

    let ctx = ui.ctx().clone();
    let board_viewport = ui.available_rect_before_wrap();
    let mut drop_targets: Vec<(ListId, Rect)> = Vec::new();
    let column_height = (board_height - 2.0).max(180.0);
    let gap = 16.0;
    let usable_width = (width - CARD_INSET * 2.0).max(100.0);
    let column_width = if lists.len() <= 4 {
        ((usable_width - gap * (lists.len().saturating_sub(1)) as f32) / lists.len() as f32)
            .clamp(300.0, 392.0)
    } else {
        LIST_WIDTH
    };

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
            // While dragging a card, scroll the board when the pointer nears an edge.
            if DragAndDrop::payload::<CardDrag>(&ctx).is_some()
                && let Some(pos) = ctx.input(|i| i.pointer.interact_pos())
            {
                let edge = 68.0;
                if pos.x > board_viewport.right() - edge {
                    ui.scroll_with_delta(vec2(-14.0, 0.0));
                    ctx.request_repaint();
                } else if pos.x < board_viewport.left() + edge {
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
                            let shadow = if list_focused {
                                Shadow {
                                    offset: [0, 5],
                                    blur: 22,
                                    spread: 0,
                                    color: alpha(ACCENT, 34),
                                }
                            } else {
                                soft_shadow(14)
                            };
                            let frame_response = Frame::new()
                                .fill(CARD)
                                .stroke(if list_focused {
                                    Stroke::new(1.5, ACCENT)
                                } else {
                                    Stroke::new(1.0, BORDER)
                                })
                                .corner_radius(16)
                                .inner_margin(Margin::same(12))
                                .shadow(shadow)
                                .show(ui, |ui| {
                                    ui.allocate_ui_with_layout(
                                        vec2(
                                            column_width - 24.0,
                                            (column_height - 24.0).max(100.0),
                                        ),
                                        Layout::top_down(Align::Min),
                                        |ui| {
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
                                            );
                                        },
                                    );
                                });
                            let rect = frame_response.response.rect;
                            if list_focused {
                                ui.painter().rect_stroke(
                                    rect.expand(3.0),
                                    19.0,
                                    Stroke::new(3.0, alpha(ACCENT, 28)),
                                    StrokeKind::Outside,
                                );
                            }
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
            });
        });

    // Drag-and-drop: find the list under the pointer when the mouse is released.
    if let Some(payload) = DragAndDrop::payload::<CardDrag>(&ctx) {
        let pointer = ctx.input(|i| i.pointer.interact_pos());

        if let Some(pos) = pointer {
            for (_, rect) in &drop_targets {
                if rect.contains(pos) {
                    let painter = ui.painter();
                    painter.add(
                        Shadow {
                            offset: [0, 6],
                            blur: 24,
                            spread: 0,
                            color: alpha(ACCENT, 70),
                        }
                        .as_shape(*rect, 16.0),
                    );
                    painter.rect_stroke(
                        rect.expand(2.0),
                        18.0,
                        Stroke::new(3.0, ACCENT),
                        StrokeKind::Outside,
                    );
                }
            }
        }

        if ctx.input(|i| i.pointer.any_released()) {
            if let Some(pos) = pointer {
                if let Some((target_list, _)) =
                    drop_targets.iter().find(|(_, rect)| rect.contains(pos))
                {
                    if payload.from_list != *target_list {
                        actions.push(UiAction::MoveCardToList {
                            card: payload.card,
                            to_list: *target_list,
                        });
                    }
                }
            }
            let _ = DragAndDrop::take_payload::<CardDrag>(&ctx);
        }
    }
}
