use eframe::egui::{Context, Key, Modifiers};

use crate::app::KardApp;
use crate::markdown::MarkdownEditorState;
use crate::model::*;

impl KardApp {
    pub(crate) fn handle_keyboard(&mut self, ctx: &Context) -> bool {
        let (prev_board, next_board, left, right, up, down, enter, shift_enter, delete, help_key) =
            ctx.input_mut(|i| {
                let prev_board = i.consume_key(Modifiers::COMMAND, Key::ArrowUp);
                let next_board = i.consume_key(Modifiers::COMMAND, Key::ArrowDown);
                let left = i.consume_key(Modifiers::NONE, Key::ArrowLeft);
                let right = i.consume_key(Modifiers::NONE, Key::ArrowRight);
                let up = i.consume_key(Modifiers::NONE, Key::ArrowUp);
                let down = i.consume_key(Modifiers::NONE, Key::ArrowDown);
                let shift_enter = i.consume_key(Modifiers::SHIFT, Key::Enter);
                let enter = i.consume_key(Modifiers::NONE, Key::Enter);
                let delete = i.consume_key(Modifiers::NONE, Key::Delete);
                let help_key = i.consume_key(Modifiers::SHIFT, Key::Questionmark)
                    || i.consume_key(Modifiers::NONE, Key::Questionmark)
                    || i.consume_key(Modifiers::SHIFT, Key::Slash);
                (
                    prev_board,
                    next_board,
                    left,
                    right,
                    up,
                    down,
                    enter,
                    shift_enter,
                    delete,
                    help_key,
                )
            });

        if !prev_board
            && !next_board
            && !left
            && !right
            && !up
            && !down
            && !enter
            && !shift_enter
            && !delete
            && !help_key
        {
            return false;
        }
        if help_key {
            self.help_open = true;
            return false;
        }
        self.normalize_focus();
        if prev_board || next_board {
            if prev_board {
                self.switch_board(-1);
            } else {
                self.switch_board(1);
            }
            return false;
        }
        if shift_enter {
            if let Some(list_id) = self.focus.list {
                self.inline_edit = Some(InlineEdit::NewCard {
                    list: list_id,
                    text: String::new(),
                    focus: true,
                });
            }
            return false;
        }
        if delete {
            if let Some(card_id) = self.focus.card {
                self.archive_card(card_id);
            }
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
        let lists = self.current_lists();
        if lists.is_empty() {
            return false;
        }

        let mut next_focus = self.focus;
        let mut scroll = false;
        if left || right {
            let target_idx = if left && list_idx > 0 {
                Some(list_idx - 1)
            } else if right && list_idx + 1 < lists.len() {
                Some(list_idx + 1)
            } else {
                None
            };

            if let Some(target_idx) = target_idx {
                let current_card_idx = self
                    .focus
                    .card
                    .and_then(|cid| lists[list_idx].cards.iter().position(|c| c.id == cid));
                let target_list = &lists[target_idx];
                let target_card = match current_card_idx {
                    Some(ci) if !target_list.cards.is_empty() => {
                        Some(target_list.cards[ci.min(target_list.cards.len() - 1)].id)
                    }
                    _ => None,
                };
                next_focus = Focus {
                    list: Some(target_list.id),
                    card: target_card,
                };
                scroll = true;
            }
        } else if down {
            let cards = &lists[list_idx].cards;
            match self.focus.card {
                None => {
                    if let Some(card) = cards.first() {
                        next_focus.card = Some(card.id);
                        scroll = true;
                    }
                }
                Some(card_id) => {
                    if let Some(ci) = cards.iter().position(|c| c.id == card_id) {
                        if ci + 1 < cards.len() {
                            next_focus.card = Some(cards[ci + 1].id);
                            scroll = true;
                        }
                    }
                }
            }
        } else if up {
            let cards = &lists[list_idx].cards;
            if let Some(card_id) = self.focus.card {
                if let Some(ci) = cards.iter().position(|c| c.id == card_id) {
                    if ci == 0 {
                        next_focus.card = None;
                    } else {
                        next_focus.card = Some(cards[ci - 1].id);
                    }
                    scroll = true;
                }
            }
        }
        self.focus = next_focus;
        scroll
    }

    pub(crate) fn open_edit_list(&mut self, list_id: ListId) {
        if let Some(list) = self.current_lists().iter().find(|l| l.id == list_id) {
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
        if let Some(list) = self.current_lists().iter().find(|l| l.id == list_id) {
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
