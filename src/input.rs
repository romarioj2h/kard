use eframe::egui::{Context, Key, Modifiers};

use crate::app::KardApp;
use crate::markdown::MarkdownEditorState;
use crate::model::*;

impl KardApp {
    pub(crate) fn handle_keyboard(&mut self, ctx: &Context) -> bool {
        let (left, right, up, down, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowLeft),
                i.consume_key(Modifiers::NONE, Key::ArrowRight),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });

        if !left && !right && !up && !down && !enter {
            return false;
        }

        self.normalize_focus();
        if self.lists.is_empty() {
            return false;
        }

        if enter {
            if let Some(card_id) = self.focus.card {
                self.open_edit_card(card_id);
            } else if let Some(list_id) = self.focus.list {
                self.open_edit_list(list_id);
            }
            return false;
        }

        let Some(list_idx) = self.focus.list.and_then(|id| self.list_index(id)) else {
            return false;
        };

        let mut scroll = false;
        if left || right {
            let target_idx = if left && list_idx > 0 {
                Some(list_idx - 1)
            } else if right && list_idx + 1 < self.lists.len() {
                Some(list_idx + 1)
            } else {
                None
            };

            if let Some(target_idx) = target_idx {
                let current_card_idx = self
                    .focus
                    .card
                    .and_then(|cid| self.lists[list_idx].cards.iter().position(|c| c.id == cid));
                let target_list = &self.lists[target_idx];
                let target_card = match current_card_idx {
                    Some(ci) if !target_list.cards.is_empty() => {
                        Some(target_list.cards[ci.min(target_list.cards.len() - 1)].id)
                    }
                    _ => None,
                };
                self.focus = Focus {
                    list: Some(target_list.id),
                    card: target_card,
                };
                scroll = true;
            }
        } else if down {
            let cards = &self.lists[list_idx].cards;
            match self.focus.card {
                None => {
                    if let Some(card) = cards.first() {
                        self.focus.card = Some(card.id);
                        scroll = true;
                    }
                }
                Some(card_id) => {
                    if let Some(ci) = cards.iter().position(|c| c.id == card_id) {
                        if ci + 1 < cards.len() {
                            self.focus.card = Some(cards[ci + 1].id);
                            scroll = true;
                        }
                    }
                }
            }
        } else if up {
            let cards = &self.lists[list_idx].cards;
            if let Some(card_id) = self.focus.card {
                if let Some(ci) = cards.iter().position(|c| c.id == card_id) {
                    if ci == 0 {
                        self.focus.card = None;
                    } else {
                        self.focus.card = Some(cards[ci - 1].id);
                    }
                    scroll = true;
                }
            }
        }

        scroll
    }

    pub(crate) fn open_edit_list(&mut self, list_id: ListId) {
        if let Some(list) = self.lists.iter().find(|l| l.id == list_id) {
            let title = list.title.clone();
            let color = list.color;
            self.focus = Focus {
                list: Some(list_id),
                card: None,
            };
            self.dialog = Some(Dialog::EditList {
                list: list_id,
                title,
                color,
                focus_title: true,
            });
        }
    }

    pub(crate) fn open_edit_card(&mut self, card_id: CardId) {
        if let Some((list_id, card)) = self.locate_card(card_id) {
            let title = card.title.clone();
            let description = card.description.clone();
            let color = card.color;
            self.focus = Focus {
                list: Some(list_id),
                card: Some(card_id),
            };
            self.dialog = Some(Dialog::EditCard {
                card: card_id,
                title,
                description,
                editor: MarkdownEditorState::default(),
                color,
                focus_title: true,
            });
        }
    }

    pub(crate) fn open_edit_list_title(&mut self, list_id: ListId) {
        if let Some(list) = self.lists.iter().find(|l| l.id == list_id) {
            let text = list.title.clone();
            self.focus = Focus {
                list: Some(list_id),
                card: None,
            };
            self.inline_edit = Some(InlineEdit::ListTitle {
                list: list_id,
                text,
                focus: true,
            });
        }
    }

    pub(crate) fn open_edit_card_title(&mut self, card_id: CardId) {
        if let Some((list_id, card)) = self.locate_card(card_id) {
            let text = card.title.clone();
            self.focus = Focus {
                list: Some(list_id),
                card: Some(card_id),
            };
            self.inline_edit = Some(InlineEdit::CardTitle {
                card: card_id,
                text,
                focus: true,
            });
        }
    }
}
