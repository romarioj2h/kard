use eframe::egui::{
    self, Align, Align2, CursorIcon, Id, Layout, Rect, ScrollArea, Sense, Stroke, Ui, pos2, vec2,
};

use crate::board_chrome::paint_tracked;
use crate::model::*;
use crate::sidebar_boards::{
    BoardItemAction, render_board_creation, sidebar_board_item, sidebar_create_board_button,
};
use crate::theme::*;
use crate::widgets::{IconKind, paint_icon_kind};

pub(crate) fn render_sidebar(
    ui: &mut Ui,
    collapsed: &mut bool,
    boards: &[Board],
    current_board_id: Option<BoardId>,
    actions: &mut Vec<UiAction>,
    logo_clicks: &mut u32,
    logo_last_click: &mut f64,
    creating_board: &mut Option<String>,
    new_board_focus: &mut bool,
) {
    let width = ui.available_width();
    let (header_rect, _) = ui.allocate_exact_size(vec2(width, 56.0), Sense::hover());
    render_sidebar_header(
        ui,
        header_rect,
        collapsed,
        actions,
        logo_clicks,
        logo_last_click,
    );

    if !*collapsed {
        let (label_rect, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
        paint_tracked(
            &ui.painter_at(label_rect),
            Align2::LEFT_CENTER,
            pos2(label_rect.left() + 8.0, label_rect.center().y),
            "BOARDS",
            semibold(10.0),
            SIDEBAR_MUTED,
            1.2,
        );
    } else {
        ui.add_space(6.0);
    }

    let footer_h = if *collapsed { 96.0 } else { 150.0 };
    let scroll_h = (ui.available_height() - footer_h).max(60.0);
    ScrollArea::vertical()
        .id_salt("sidebar_boards_scroll")
        .max_height(scroll_h)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
            if boards.is_empty() && !*collapsed {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("No boards yet")
                        .font(regular(12.0))
                        .color(SIDEBAR_FAINT),
                );
            }
            for board in boards {
                let active = current_board_id == Some(board.id);
                if let Some(item_action) = sidebar_board_item(ui, board, active, *collapsed) {
                    match item_action {
                        BoardItemAction::Select => actions.push(UiAction::SelectBoard(board.id)),
                        BoardItemAction::Delete => {
                            actions.push(UiAction::RequestDeleteBoard(board.id))
                        }
                    }
                }
            }
            ui.add_space(2.0);
            let mut close_creation = false;
            if let Some(draft) = creating_board.as_mut() {
                close_creation = render_board_creation(ui, draft, new_board_focus, actions);
            } else if sidebar_create_board_button(ui, *collapsed) {
                actions.push(UiAction::StartNewBoard);
            }
            if close_creation {
                *creating_board = None;
                *new_board_focus = false;
            }
        });

    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        if sidebar_data_button(
            ui,
            Id::new("sidebar_import"),
            "Import data",
            IconKind::Upload,
            *collapsed,
        ) {
            actions.push(UiAction::OpenImport);
        }
        if sidebar_data_button(
            ui,
            Id::new("sidebar_export"),
            "Export data",
            IconKind::Download,
            *collapsed,
        ) {
            actions.push(UiAction::OpenExport);
        }
        if !*collapsed {
            ui.add_space(6.0);
            let (label_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
            paint_tracked(
                &ui.painter_at(label_rect),
                Align2::LEFT_CENTER,
                pos2(label_rect.left() + 8.0, label_rect.center().y),
                "DATA",
                semibold(10.0),
                SIDEBAR_MUTED,
                1.2,
            );
        }
        ui.add_space(6.0);
        let (line_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter_at(line_rect).line_segment(
            [
                pos2(line_rect.left(), line_rect.center().y),
                pos2(line_rect.right(), line_rect.center().y),
            ],
            Stroke::new(1.0, SIDEBAR_RAISED),
        );
    });
}

fn render_sidebar_header(
    ui: &mut Ui,
    rect: Rect,
    collapsed: &mut bool,
    actions: &mut Vec<UiAction>,
    logo_clicks: &mut u32,
    logo_last_click: &mut f64,
) {
    let painter = ui.painter_at(rect);
    let cy = rect.center().y;
    if *collapsed {
        let toggle_rect = Rect::from_center_size(pos2(rect.center().x, cy), vec2(32.0, 32.0));
        let response = ui
            .interact(toggle_rect, Id::new("sidebar_toggle"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Expand sidebar");
        if response.hovered() {
            painter.rect_filled(toggle_rect, 6.0, SIDEBAR_RAISED);
        }
        paint_icon_kind(
            &painter,
            toggle_rect.center(),
            19.0,
            IconKind::PanelOpen,
            if response.hovered() {
                SIDEBAR_TEXT
            } else {
                SIDEBAR_MUTED
            },
        );
        if response.clicked() {
            *collapsed = false;
        }
    } else {
        let logo_rect = Rect::from_min_size(pos2(rect.left(), rect.top()), vec2(110.0, 56.0));
        let logo_response = ui
            .interact(logo_rect, Id::new("sidebar_logo"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Click me 5 times for a surprise!");
        if logo_response.clicked() {
            let now = ui.ctx().input(|i| i.time);
            if now - *logo_last_click > 2.0 {
                *logo_clicks = 0;
            }
            *logo_clicks = logo_clicks.saturating_add(1);
            *logo_last_click = now;
            if *logo_clicks >= 5 {
                *logo_clicks = 0;
                actions.push(UiAction::OpenEasterEgg);
            }
        }
        paint_logo(&painter, pos2(rect.left() + 20.0, cy), 26.0);
        painter.text(
            pos2(rect.left() + 40.0, cy),
            Align2::LEFT_CENTER,
            "Kard",
            bold(17.0),
            SIDEBAR_TEXT,
        );
        let toggle_rect =
            Rect::from_min_size(pos2(rect.right() - 34.0, cy - 16.0), vec2(32.0, 32.0));
        let response = ui
            .interact(toggle_rect, Id::new("sidebar_toggle"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Collapse sidebar");
        if response.hovered() {
            painter.rect_filled(toggle_rect, 6.0, SIDEBAR_RAISED);
        }
        paint_icon_kind(
            &painter,
            toggle_rect.center(),
            19.0,
            IconKind::PanelClose,
            if response.hovered() {
                SIDEBAR_TEXT
            } else {
                SIDEBAR_MUTED
            },
        );
        if response.clicked() {
            *collapsed = true;
        }
    }
    painter.line_segment(
        [
            pos2(rect.left(), rect.bottom() - 0.5),
            pos2(rect.right(), rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, SIDEBAR_RAISED),
    );
}

fn sidebar_data_button(ui: &mut Ui, id: Id, label: &str, icon: IconKind, collapsed: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.1);
    let painter = ui.painter_at(rect);
    if hover > 0.0 {
        painter.rect_filled(rect, 6.0, mix(SIDEBAR, SIDEBAR_RAISED, hover));
    }
    let color = mix(SIDEBAR_MUTED, SIDEBAR_TEXT, hover);
    if collapsed {
        paint_icon_kind(&painter, rect.center(), 17.0, icon, color);
    } else {
        paint_icon_kind(
            &painter,
            pos2(rect.left() + 16.0, rect.center().y),
            16.0,
            icon,
            color,
        );
        painter.text(
            pos2(rect.left() + 30.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            medium(13.0),
            color,
        );
    }
    response.clicked()
}

pub(crate) fn truncate_label(label: &str, max_chars: usize) -> String {
    if label.chars().count() <= max_chars {
        label.to_owned()
    } else {
        let mut out: String = label.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
