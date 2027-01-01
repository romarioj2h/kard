use eframe::egui::{
    self, Align, Align2, CursorIcon, Frame, Id, Key, Layout, Margin, Modifiers, Rect, Sense,
    Stroke, TextEdit, Ui, pos2, vec2,
};

use crate::model::*;
use crate::sidebar::truncate_label;
use crate::theme::*;
use crate::widgets::{IconKind, paint_icon_kind, pill_button};

pub(crate) enum BoardItemAction {
    Select,
    Delete,
}

pub(crate) fn sidebar_board_item(
    ui: &mut Ui,
    board: &Board,
    active: bool,
    collapsed: bool,
) -> Option<BoardItemAction> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    if collapsed {
        let response = ui
            .interact(rect, Id::new(("sidebar_board", board.id.0)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(&board.title);
        let hover = ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            response.hovered() && !active,
            0.1,
        );
        let painter = ui.painter_at(rect);
        let fill = if active {
            ACCENT
        } else if hover > 0.0 {
            mix(SIDEBAR, SIDEBAR_RAISED, hover)
        } else {
            SIDEBAR
        };
        painter.rect_filled(rect, 6.0, fill);
        let text_color = if active {
            SIDEBAR_TEXT
        } else {
            mix(SIDEBAR_MUTED, SIDEBAR_TEXT, hover * 0.7)
        };
        let initial = board
            .title
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_owned());
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            initial,
            bold(12.0),
            text_color,
        );
        return response.clicked().then_some(BoardItemAction::Select);
    }

    let delete_w = 26.0;
    let select_rect = Rect::from_min_size(rect.min, vec2((width - delete_w).max(10.0), 36.0));
    let delete_rect = Rect::from_min_max(pos2(rect.right() - delete_w, rect.top()), rect.max);
    let select_response = ui
        .interact(
            select_rect,
            Id::new(("sidebar_board", board.id.0)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let delete_response = ui
        .interact(
            delete_rect,
            Id::new(("sidebar_board_delete", board.id.0)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Delete board");
    let hovered = select_response.hovered() || delete_response.hovered();
    let hover =
        ui.ctx()
            .animate_bool_with_time(select_response.id.with("hover"), hovered && !active, 0.1);
    let painter = ui.painter_at(rect);
    let fill = if active {
        ACCENT
    } else if hover > 0.0 {
        mix(SIDEBAR, SIDEBAR_RAISED, hover)
    } else {
        SIDEBAR
    };
    painter.rect_filled(rect, 6.0, fill);
    let text_color = if active {
        SIDEBAR_TEXT
    } else {
        mix(SIDEBAR_MUTED, SIDEBAR_TEXT, hover * 0.7)
    };
    let title = truncate_label(&board.title, 20);
    painter.text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        medium(13.5),
        text_color,
    );
    if hovered || active {
        let x_color = if delete_response.hovered() {
            SIDEBAR_TEXT
        } else {
            mix(SIDEBAR_MUTED, SIDEBAR_TEXT, 0.4)
        };
        paint_icon_kind(&painter, delete_rect.center(), 13.0, IconKind::X, x_color);
    }
    if delete_response.clicked() {
        Some(BoardItemAction::Delete)
    } else if select_response.clicked() {
        Some(BoardItemAction::Select)
    } else {
        None
    }
}

pub(crate) fn sidebar_create_board_button(ui: &mut Ui, collapsed: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Create new board");
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.1);
    let painter = ui.painter_at(rect);
    if hover > 0.0 {
        painter.rect_filled(rect, 6.0, mix(SIDEBAR, SIDEBAR_RAISED, hover));
    }
    let color = mix(SIDEBAR_MUTED, SIDEBAR_TEXT, hover);
    if collapsed {
        paint_plus(&painter, rect.center(), 12.0, color, 1.7);
    } else {
        paint_plus(
            &painter,
            pos2(rect.left() + 14.0, rect.center().y),
            11.0,
            color,
            1.7,
        );
        painter.text(
            pos2(rect.left() + 28.0, rect.center().y),
            Align2::LEFT_CENTER,
            "Create new board",
            medium(13.0),
            color,
        );
    }
    response.clicked()
}

pub(crate) fn render_board_creation(
    ui: &mut Ui,
    text: &mut String,
    focus: &mut bool,
    actions: &mut Vec<UiAction>,
) -> bool {
    let mut commit = false;
    let mut cancel = false;
    let width = ui.available_width();
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        let field = Frame::new()
            .fill(SIDEBAR_RAISED)
            .stroke(Stroke::new(1.0, alpha(ACCENT_LIGHT, 90)))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 6));
        let field_response = field.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(
                TextEdit::singleline(text)
                    .frame(Frame::NONE)
                    .hint_text("Board name...")
                    .font(regular(13.0))
                    .text_color(SIDEBAR_TEXT)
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
                Stroke::new(1.5, ACCENT_LIGHT),
                egui::StrokeKind::Inside,
            );
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let (create_rect, _) = ui.allocate_exact_size(vec2(64.0, 28.0), Sense::hover());
            if pill_button(
                ui,
                Id::new("sidebar_board_create"),
                create_rect,
                "Create",
                true,
                !text.trim().is_empty(),
            ) {
                commit = true;
            }
            let (cancel_rect, _) = ui.allocate_exact_size(vec2(56.0, 28.0), Sense::hover());
            let cancel_response = ui
                .interact(cancel_rect, Id::new("sidebar_board_cancel"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let cancel_hover = ui.ctx().animate_bool_with_time(
                cancel_response.id.with("hover"),
                cancel_response.hovered(),
                0.1,
            );
            let cancel_color = mix(SIDEBAR_MUTED, SIDEBAR_TEXT, cancel_hover);
            if cancel_hover > 0.0 {
                ui.painter_at(cancel_rect).rect_filled(
                    cancel_rect,
                    6.0,
                    mix(SIDEBAR, SIDEBAR_RAISED, cancel_hover),
                );
            }
            ui.painter_at(cancel_rect).text(
                cancel_rect.center(),
                Align2::CENTER_CENTER,
                "Cancel",
                medium(12.0),
                cancel_color,
            );
            if cancel_response.clicked() {
                cancel = true;
            }
        });
        let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if escape {
            cancel = true;
        } else if enter {
            commit = true;
        } else if response.lost_focus() && !commit && !cancel {
            commit = true;
        }
    });
    if commit {
        let trimmed = text.trim().to_owned();
        if !trimmed.is_empty() {
            actions.push(UiAction::CreateBoard { title: trimmed });
        }
        true
    } else {
        cancel
    }
}
