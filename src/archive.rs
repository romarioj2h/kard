use eframe::egui::{
    self, Align, Align2, Context, Frame, Id, Layout, Margin, RichText, ScrollArea, Sense, Stroke,
    Ui, pos2, vec2,
};

use crate::app::KardApp;
use crate::card::paint_card_accent;
use crate::markdown::{self, MarkdownEditorState};
use crate::model::*;
use crate::theme::*;
use crate::widgets::pill_button;

impl KardApp {
    pub(crate) fn archive_card(&mut self, card_id: CardId) {
        let focus = self.focus;
        let mut new_focus = None;
        let mut archived = None;
        for list in &mut self.lists {
            if let Some(pos) = list.cards.iter().position(|c| c.id == card_id) {
                let card = list.cards.remove(pos);
                archived = Some(ArchivedCard {
                    id: card.id,
                    title: card.title,
                    description: card.description,
                    color: card.color,
                    list_id: list.id,
                    list_title: list.title.clone(),
                    list_color: list.color,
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
        let target_list = if let Some(list) = self
            .lists
            .iter_mut()
            .find(|list| list.id == archived.list_id)
        {
            list.id
        } else if !self.lists.is_empty() {
            self.lists[0].id
        } else {
            let list_id = ListId(self.next_id);
            self.next_id = self.next_id.saturating_add(1);
            self.lists.push(List {
                id: list_id,
                title: normalize_title(&archived.list_title, "Restored list"),
                color: archived.list_color,
                cards: Vec::new(),
            });
            list_id
        };
        if let Some(list) = self.lists.iter_mut().find(|list| list.id == target_list) {
            list.cards.push(card);
        }
        self.focus = Focus {
            list: Some(target_list),
            card: Some(new_id),
        };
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
    let modal_id = Id::new("archive_dialog");
    let modal = egui::Modal::new(modal_id)
        .area(egui::Modal::default_area(modal_id).default_size(viewport.size()))
        .frame(Frame::new().fill(CARD).inner_margin(Margin::same(24)))
        .show(ctx, |ui| {
            let content_width = (viewport.width() - 48.0).max(320.0);
            let content_height = (viewport.height() - 48.0).max(200.0);
            ui.allocate_ui_with_layout(
                vec2(content_width, content_height),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(content_width);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("ARCHIVE")
                                    .font(semibold(10.0))
                                    .color(ACCENT_TEXT),
                            );
                            ui.label(RichText::new("Archived cards").font(bold(24.0)).color(INK));
                            let count = archive.len();
                            ui.label(
                                RichText::new(format!(
                                    "{} archived card{}",
                                    count,
                                    if count == 1 { "" } else { "s" }
                                ))
                                .font(regular(11.5))
                                .color(MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                            let (close_rect, _) =
                                ui.allocate_exact_size(vec2(88.0, 34.0), Sense::hover());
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
                    ui.add_space(14.0);
                    let list_height = (content_height - 86.0).max(120.0);
                    ScrollArea::vertical()
                        .id_salt("archive_scroll")
                        .max_height(list_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if archive.is_empty() {
                                let (rect, _) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 220.0),
                                    Sense::hover(),
                                );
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
                                    "Use a card's context menu to archive it.",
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
                },
            );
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
        .fill(archived.color.card_bg())
        .stroke(Stroke::new(1.0, archived.color.border()))
        .corner_radius(14)
        .inner_margin(Margin {
            left: 18,
            right: 14,
            top: 12,
            bottom: 12,
        });
    let response = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let controls_width = 228.0;
            let text_width = (ui.available_width() - controls_width).max(140.0);
            ui.vertical(|ui| {
                ui.set_width(text_width);
                ui.label(
                    RichText::new(&archived.title)
                        .font(semibold(15.5))
                        .color(INK),
                );
                ui.label(
                    RichText::new(format!("Archived from {}", archived.list_title))
                        .font(regular(11.0))
                        .color(MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                let (delete_rect, _) = ui.allocate_exact_size(vec2(118.0, 30.0), Sense::hover());
                if pill_button(
                    ui,
                    ui.make_persistent_id(("archive_delete", archived.id.0)),
                    delete_rect,
                    "Delete forever",
                    false,
                    true,
                ) {
                    *action = Some(UiAction::DeleteArchivedCard(archived.id));
                }
                ui.add_space(6.0);
                let (restore_rect, _) = ui.allocate_exact_size(vec2(84.0, 30.0), Sense::hover());
                if pill_button(
                    ui,
                    ui.make_persistent_id(("archive_restore", archived.id.0)),
                    restore_rect,
                    "Restore",
                    true,
                    true,
                ) {
                    *action = Some(UiAction::RestoreArchivedCard(archived.id));
                }
            });
        });
        if !archived.description.trim().is_empty() {
            ui.add_space(10.0);
            Frame::new()
                .fill(BG)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(10)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    markdown::markdown_preview(ui, &archived.description, editor_state);
                });
        }
    });
    paint_card_accent(ui, response.response.rect, archived.color.accent());
}
