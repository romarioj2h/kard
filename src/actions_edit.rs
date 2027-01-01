use crate::app::KardApp;
use crate::model::*;

impl KardApp {
    pub(crate) fn delete_card(&mut self, card_id: CardId) {
        let focus = self.focus;
        let mut new_focus = None;
        if let Some(lists) = self.current_lists_mut() {
            for list in lists {
                if let Some(pos) = list.cards.iter().position(|c| c.id == card_id) {
                    list.cards.remove(pos);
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

    pub(crate) fn delete_list(&mut self, list_id: ListId) {
        let Some(pos) = self.list_index(list_id) else {
            return;
        };
        let card_ids: Vec<CardId> = self.current_lists()[pos]
            .cards
            .iter()
            .map(|c| c.id)
            .collect();
        for card_id in card_ids {
            self.archive_card(card_id);
        }
        let Some(pos) = self.list_index(list_id) else {
            return;
        };
        if let Some(lists) = self.current_lists_mut() {
            lists.remove(pos);
        }
        let focus_valid = self
            .focus
            .list
            .is_some_and(|id| self.list_index(id).is_some());
        if !focus_valid {
            let lists = self.current_lists();
            if let Some(list) = lists.get(pos.min(lists.len().saturating_sub(1))) {
                self.focus = Focus {
                    list: Some(list.id),
                    card: None,
                };
            } else {
                self.focus = Focus::default();
            }
        }
        if matches!(
            &self.inline_edit,
            Some(InlineEdit::ListTitle { list, .. } | InlineEdit::NewCard { list, .. })
                if *list == list_id
        ) {
            self.inline_edit = None;
        }
    }

    pub(crate) fn move_card(&mut self, card_id: CardId, to_list: ListId) {
        let Some(target_pos) = self.list_index(to_list) else {
            return;
        };
        let Some(lists) = self.current_lists_mut() else {
            return;
        };
        let mut found = None;
        for (list_idx, list) in lists.iter().enumerate() {
            if let Some(card_idx) = list.cards.iter().position(|c| c.id == card_id) {
                found = Some((list_idx, card_idx));
                break;
            }
        }
        let Some((src_list_idx, src_card_idx)) = found else {
            return;
        };
        if src_list_idx == target_pos {
            return;
        }
        let card = lists[src_list_idx].cards.remove(src_card_idx);
        let card_id = card.id;
        lists[target_pos].cards.push(card);
        self.focus = Focus {
            list: Some(to_list),
            card: Some(card_id),
        };
    }

    pub(crate) fn move_card_before(
        &mut self,
        card_id: CardId,
        to_list: ListId,
        before: Option<CardId>,
    ) {
        let Some(target_pos) = self.list_index(to_list) else {
            return;
        };
        let Some(lists) = self.current_lists_mut() else {
            return;
        };
        let Some(src_list_idx) = lists
            .iter()
            .position(|list| list.cards.iter().any(|c| c.id == card_id))
        else {
            return;
        };
        let Some(src_card_idx) = lists[src_list_idx]
            .cards
            .iter()
            .position(|c| c.id == card_id)
        else {
            return;
        };
        if src_list_idx == target_pos && before == Some(card_id) {
            return;
        }
        let card = lists[src_list_idx].cards.remove(src_card_idx);
        let insert_at = before
            .and_then(|before_id| {
                lists[target_pos]
                    .cards
                    .iter()
                    .position(|c| c.id == before_id)
            })
            .unwrap_or(lists[target_pos].cards.len());
        lists[target_pos].cards.insert(insert_at, card);
        self.focus = Focus {
            list: Some(to_list),
            card: Some(card_id),
        };
    }

    pub(crate) fn save_dialog(&mut self, dialog: Dialog) {
        self.dirty = true;
        match dialog {
            Dialog::NewList { title, color, .. } => {
                if self.current_board_id.is_none() {
                    return;
                }
                let id = ListId(self.next_id);
                self.next_id += 1;
                let title = normalize_title(&title, "Untitled list");
                if let Some(lists) = self.current_lists_mut() {
                    lists.push(List {
                        id,
                        title,
                        color,
                        cards: Vec::new(),
                    });
                    self.focus = Focus {
                        list: Some(id),
                        card: None,
                    };
                }
            }
            Dialog::EditList {
                list, title, color, ..
            } => {
                if let Some(lists) = self.current_lists_mut() {
                    if let Some(l) = lists.iter_mut().find(|l| l.id == list) {
                        let fallback = l.title.clone();
                        l.title = normalize_title(&title, &fallback);
                        l.color = color;
                    }
                }
            }
            Dialog::NewCard {
                list,
                title,
                description,
                color,
                ..
            } => {
                let id = CardId(self.next_id);
                self.next_id += 1;
                let title = normalize_title(&title, "Untitled card");
                if let Some(lists) = self.current_lists_mut() {
                    if let Some(l) = lists.iter_mut().find(|l| l.id == list) {
                        l.cards.push(Card {
                            id,
                            title,
                            description,
                            color,
                        });
                        self.focus = Focus {
                            list: Some(list),
                            card: Some(id),
                        };
                    }
                }
            }
            Dialog::EditCard {
                card,
                title,
                description,
                color,
                ..
            } => {
                let mut found_list = None;
                if let Some(lists) = self.current_lists_mut() {
                    for list in lists {
                        if let Some(c) = list.cards.iter_mut().find(|c| c.id == card) {
                            let fallback = c.title.clone();
                            c.title = normalize_title(&title, &fallback);
                            c.description = description;
                            c.color = color;
                            found_list = Some(list.id);
                            break;
                        }
                    }
                }
                if let Some(list_id) = found_list {
                    self.focus = Focus {
                        list: Some(list_id),
                        card: Some(card),
                    };
                }
            }
        }
    }
}
