use eframe::egui::{
    self, Align, Align2, Context, Frame, Id, Layout, Margin, RichText, ScrollArea, Sense, Stroke,
    Ui, pos2, vec2,
};

use crate::app::KardApp;
use crate::data::format_unix_date;
use crate::markdown::{self, MarkdownEditorState};
use crate::model::*;
use crate::theme::*;
use crate::widgets::{IconKind, danger_soft_button, icon_button, pill_button, soft_primary_button};

impl KardApp {
    pub(crate) fn archive_card(&mut self, card_id: CardId) {
        let focus = self.focus;
        let board_id = self.current_board_id;
        let mut new_focus = None;
        let mut archived = None;
        if let Some(lists) = self.current_lists_mut() {
            for list in lists {
                if let Some(pos) = list.cards.iter().position(|c| c.id == card_id) {
                    let card = list.cards.remove(pos);
                    archived = Some(ArchivedCard {
                        id: card.id,
                        board_id,
                        title: card.title,
                        description: card.description,
                        color: card.color,
                        list_id: list.id,
                        list_title: list.title.clone(),
                        list_color: list.color,
                        archived_at: crate::data::unix_now(),
                    });
                    if focus.list == Some(list.id) && focus.card == Some(card_id) {
                        let next_card = if list.cards.is_empty() {
                            None
                        } else {
                            Some(list.cards[pos.min(list.cards.len() - 1)].id)
                        };
                        new_focus = Some(Focus {
                            list: Some(list.id),
                            card: next_card,
                        });
                    }
                    break;
                }
            }
        }
        let Some(archived) = archived else {
            return;
        };
        self.archive.insert(0, archived);
        self.dirty = true;
        self.archive_dirty = true;
        if let Some(new_focus) = new_focus {
            self.focus = new_focus;
        }
        if matches!(
            &self.inline_edit,
            Some(InlineEdit::CardTitle { card, .. }) if *card == card_id
        ) {
            self.inline_edit = None;
        }
    }

    pub(crate) fn restore_archived_card(&mut self, archived_id: CardId) {
        let Some(pos) = self.archive.iter().position(|card| card.id == archived_id) else {
            return;
        };
        let archived = self.archive.remove(pos);
        let new_id = CardId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        let card = Card {
            id: new_id,
            title: archived.title,
            description: archived.description,
            color: archived.color,
        };
        let target_board_id = archived
            .board_id
            .filter(|id| self.board_index(*id).is_some())
            .or(self
                .current_board_id
                .filter(|id| self.board_index(*id).is_some()))
            .or_else(|| self.boards.first().map(|board| board.id));
        let Some(target_board_id) = target_board_id else {
            let board_id = BoardId(self.next_id);
            self.next_id = self.next_id.saturating_add(1);
            let list_id = ListId(self.next_id);
            self.next_id = self.next_id.saturating_add(1);
            self.boards.push(Board {
                id: board_id,
                title: "Restored board".to_owned(),
                background: None,
                lists: vec![List {
                    id: list_id,
                    title: normalize_title(&archived.list_title, "Restored list"),
                    color: archived.list_color,
                    cards: vec![card],
                }],
            });
            self.current_board_id = Some(board_id);
            self.focus = Focus {
                list: Some(list_id),
                card: Some(new_id),
            };
            self.dirty = true;
            self.archive_dirty = true;
            return;
        };
        let Some(board_idx) = self.board_index(target_board_id) else {
            return;
        };
        let has_original_list = self.boards[board_idx]
            .lists
            .iter()
            .any(|list| list.id == archived.list_id);
        let new_list_id = if !has_original_list && self.boards[board_idx].lists.is_empty() {
            let list_id = ListId(self.next_id);
            self.next_id = self.next_id.saturating_add(1);
            self.boards[board_idx].lists.push(List {
                id: list_id,
                title: normalize_title(&archived.list_title, "Restored list"),
                color: archived.list_color,
                cards: Vec::new(),
            });
            Some(list_id)
        } else {
            None
        };
        let target_list = if has_original_list {
            archived.list_id
        } else if let Some(list_id) = new_list_id {
            list_id
        } else if let Some(list) = self.boards[board_idx].lists.first() {
            list.id
        } else {
            return;
        };
        if let Some(list) = self.boards[board_idx]
            .lists
            .iter_mut()
            .find(|list| list.id == target_list)
        {
            list.cards.push(card);
        }
        self.current_board_id = Some(target_board_id);
        self.focus = Focus {
            list: Some(target_list),
            card: Some(new_id),
        };
        self.scroll_to_focus = true;
        self.dirty = true;
        self.archive_dirty = true;
    }

    pub(crate) fn delete_archived_card(&mut self, archived_id: CardId) {
        let before = self.archive.len();
        self.archive.retain(|card| card.id != archived_id);
        if self.archive.len() != before {
            self.archive_dirty = true;
        }
    }
}

pub(crate) fn show_archive_modal(
    ctx: &Context,
    archive: &[ArchivedCard],
    editor_state: &mut MarkdownEditorState,
) -> Option<UiAction> {
    let mut action = None;
    let viewport = ctx.content_rect();
    let modal_width = (viewport.width() - 48.0).clamp(320.0, 720.0);
    let max_list_height = (viewport.height() * 0.8 - 170.0).max(140.0);
    let modal_id = Id::new("archive_dialog");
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
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Archived Cards")
                            .font(semibold(18.0))
                            .color(INK),
                    );
                    let count = archive.len();
                    ui.label(
                        RichText::new(format!(
                            "{} archived card{}",
                            count,
                            if count == 1 { "" } else { "s" }
                        ))
                        .font(regular(12.0))
                        .color(MUTED),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    if icon_button(ui, Id::new("archive_close_x"), IconKind::X, "Close archive") {
                        action = Some(UiAction::CloseArchive);
                    }
                });
            });
            ui.add_space(14.0);
            ScrollArea::vertical()
                .id_salt("archive_scroll")
                .max_height(max_list_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if archive.is_empty() {
                        let (rect, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 180.0), Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.text(
                            pos2(rect.center().x, rect.center().y - 10.0),
                            Align2::CENTER_CENTER,
                            "No archived cards",
                            semibold(16.0),
                            MUTED,
                        );
                        painter.text(
                            pos2(rect.center().x, rect.center().y + 14.0),
                            Align2::CENTER_CENTER,
                            "Archive a card from its context menu to see it here.",
                            regular(12.5),
                            FAINT,
                        );
                    } else {
                        for archived in archive {
                            render_archived_card(ui, archived, editor_state, &mut action);
                            ui.add_space(10.0);
                        }
                    }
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
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (close_rect, _) = ui.allocate_exact_size(vec2(84.0, 36.0), Sense::hover());
                if pill_button(
                    ui,
                    Id::new("archive_close"),
                    close_rect,
                    "Close",
                    false,
                    true,
                ) {
                    action = Some(UiAction::CloseArchive);
                }
            });
        });
    if modal.should_close() {
        action = Some(UiAction::CloseArchive);
    }
    action
}

pub(crate) fn render_archived_card(
    ui: &mut Ui,
    archived: &ArchivedCard,
    editor_state: &mut MarkdownEditorState,
    action: &mut Option<UiAction>,
) {
    let frame = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(12, 12));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let full_width = ui.available_width();
        let controls_width = 224.0;
        let text_width = (full_width - 16.0 - controls_width).max(140.0);
        ui.horizontal(|ui| {
            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
            let dot_color = if archived.color == PaletteColor::Slate {
                BORDER_STRONG
            } else {
                archived.color.accent()
            };
            ui.painter().circle_filled(
                pos2(dot_rect.center().x, dot_rect.top() + 7.0),
                4.0,
                dot_color,
            );
            ui.vertical(|ui| {
                ui.set_width(text_width);
                ui.label(
                    RichText::new(&archived.title)
                        .font(semibold(14.0))
                        .color(INK),
                );
                let date = format_unix_date(archived.archived_at);
                let meta = if date.is_empty() {
                    format!("From: {}", archived.list_title)
                } else {
                    format!("From: {}  •  Archived {}", archived.list_title, date)
                };
                ui.label(RichText::new(meta).font(regular(11.0)).color(MUTED));
                if !archived.description.trim().is_empty() {
                    ui.add_space(8.0);
                    Frame::new()
                        .fill(BG)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(6)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            markdown::markdown_preview(ui, &archived.description, editor_state);
                        });
                }
            });
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                let (restore_rect, _) = ui.allocate_exact_size(vec2(86.0, 30.0), Sense::hover());
                if soft_primary_button(
                    ui,
                    ui.make_persistent_id(("archive_restore", archived.id.0)),
                    restore_rect,
                    "Restore",
                    true,
                ) {
                    *action = Some(UiAction::RestoreArchivedCard(archived.id));
                }
                ui.add_space(6.0);
                let (delete_rect, _) = ui.allocate_exact_size(vec2(118.0, 30.0), Sense::hover());
                if danger_soft_button(
                    ui,
                    ui.make_persistent_id(("archive_delete", archived.id.0)),
                    delete_rect,
                    "Delete forever",
                    true,
                ) {
                    *action = Some(UiAction::DeleteArchivedCard(archived.id));
                }
            });
        });
    });
}
