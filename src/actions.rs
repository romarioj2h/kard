use crate::app::KardApp;
use crate::markdown::MarkdownEditorState;
use crate::model::*;

impl KardApp {
    pub(crate) fn apply_actions(&mut self, actions: Vec<UiAction>) {
        for action in actions {
            self.apply_action(action);
        }
    }

    pub(crate) fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::SetFocus { list, card } => {
                self.focus = Focus {
                    list: Some(list),
                    card,
                };
                self.scroll_to_focus = true;
            }
            UiAction::OpenNewList => {
                self.dialog = Some(Dialog::NewList {
                    title: String::new(),
                    color: PaletteColor::Blue,
                    focus_title: true,
                });
            }
            UiAction::OpenNewListInline => {
                self.dialog = None;
                self.inline_edit = Some(InlineEdit::NewList {
                    text: String::new(),
                    focus: true,
                });
            }
            UiAction::CreateListInline { title } => {
                let id = ListId(self.next_id);
                self.next_id += 1;
                let title = normalize_title(&title, "Untitled list");
                self.lists.push(List {
                    id,
                    title,
                    color: PaletteColor::Blue,
                    cards: Vec::new(),
                });
                self.focus = Focus {
                    list: Some(id),
                    card: None,
                };
                self.scroll_to_focus = true;
                self.dirty = true;
            }
            UiAction::OpenEditList(id) => self.open_edit_list(id),
            UiAction::OpenEditListTitle(id) => self.open_edit_list_title(id),
            UiAction::OpenNewCard(list) => {
                self.focus = Focus {
                    list: Some(list),
                    card: None,
                };
                self.dialog = Some(Dialog::NewCard {
                    list,
                    title: String::new(),
                    description: String::new(),
                    editor: MarkdownEditorState::default(),
                    color: PaletteColor::Slate,
                    focus_title: true,
                });
            }
            UiAction::OpenNewCardInline(list) => {
                if self.list_index(list).is_some() {
                    self.focus = Focus {
                        list: Some(list),
                        card: None,
                    };
                    self.inline_edit = Some(InlineEdit::NewCard {
                        list,
                        text: String::new(),
                        focus: true,
                    });
                }
            }
            UiAction::CreateCardInline { list, title } => {
                let id = CardId(self.next_id);
                self.next_id += 1;
                let title = normalize_title(&title, "Untitled card");
                if let Some(target) = self.lists.iter_mut().find(|l| l.id == list) {
                    target.cards.push(Card {
                        id,
                        title,
                        description: String::new(),
                        color: PaletteColor::Slate,
                    });
                    self.focus = Focus {
                        list: Some(list),
                        card: Some(id),
                    };
                    self.dirty = true;
                }
            }
            UiAction::OpenEditCard(id) => self.open_edit_card(id),
            UiAction::OpenEditCardTitle(id) => self.open_edit_card_title(id),
            UiAction::DeleteCard(id) => {
                self.delete_card(id);
                self.dirty = true;
            }
            UiAction::DeleteList(id) => {
                self.delete_list(id);
                self.dirty = true;
            }
            UiAction::ArchiveCard(id) => self.archive_card(id),
            UiAction::OpenArchive => {
                self.dialog = None;
                self.inline_edit = None;
                self.help_open = false;
                self.background_open = false;
                self.data_dialog = None;
                self.archive_open = true;
            }
            UiAction::CloseArchive => {
                self.archive_open = false;
            }
            UiAction::RestoreArchivedCard(id) => self.restore_archived_card(id),
            UiAction::DeleteArchivedCard(id) => self.delete_archived_card(id),
            UiAction::SetCardColor { card, color } => {
                for list in &mut self.lists {
                    if let Some(card) = list.cards.iter_mut().find(|c| c.id == card) {
                        card.color = color;
                        self.dirty = true;
                        break;
                    }
                }
            }
            UiAction::MoveCardToList { card, to_list } => {
                self.move_card(card, to_list);
                self.dirty = true;
            }
            UiAction::MoveCardBefore {
                card,
                to_list,
                before,
            } => {
                self.move_card_before(card, to_list, before);
                self.dirty = true;
            }
            UiAction::CommitInlineListTitle { list, text } => {
                if let Some(list) = self.lists.iter_mut().find(|l| l.id == list) {
                    let fallback = list.title.clone();
                    list.title = normalize_title(&text, &fallback);
                    self.dirty = true;
                }
            }
            UiAction::CommitInlineCardTitle { card, text } => {
                for list in &mut self.lists {
                    if let Some(card) = list.cards.iter_mut().find(|c| c.id == card) {
                        let fallback = card.title.clone();
                        card.title = normalize_title(&text, &fallback);
                        self.dirty = true;
                        break;
                    }
                }
            }
            UiAction::OpenHelp => {
                self.help_open = true;
            }
            UiAction::OpenBackground => {
                self.background_open = true;
            }
            UiAction::OpenExport => {
                self.inline_edit = None;
                self.archive_open = false;
                self.help_open = false;
                self.background_open = false;
                self.data_dialog = Some(DataDialog::new(DataDialogMode::Export));
            }
            UiAction::OpenImport => {
                self.inline_edit = None;
                self.archive_open = false;
                self.help_open = false;
                self.background_open = false;
                self.data_dialog = Some(DataDialog::new(DataDialogMode::Import));
            }
            UiAction::OpenEasterEgg => {
                self.easter_open = true;
            }
        }
    }

    pub(crate) fn delete_card(&mut self, card_id: CardId) {
        let focus = self.focus;
        let mut new_focus = None;
        for list in &mut self.lists {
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
        let card_ids: Vec<CardId> = self.lists[pos].cards.iter().map(|c| c.id).collect();
        for card_id in card_ids {
            self.archive_card(card_id);
        }
        let Some(pos) = self.list_index(list_id) else {
            return;
        };
        self.lists.remove(pos);
        let focus_valid = self
            .focus
            .list
            .is_some_and(|id| self.lists.iter().any(|l| l.id == id));
        if !focus_valid {
            if let Some(list) = self.lists.get(pos.min(self.lists.len().saturating_sub(1))) {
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
        let mut found = None;
        for (list_idx, list) in self.lists.iter().enumerate() {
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
        let card = self.lists[src_list_idx].cards.remove(src_card_idx);
        let card_id = card.id;
        self.lists[target_pos].cards.push(card);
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
        let Some(src_list_idx) = self
            .lists
            .iter()
            .position(|list| list.cards.iter().any(|c| c.id == card_id))
        else {
            return;
        };
        let Some(src_card_idx) = self.lists[src_list_idx]
            .cards
            .iter()
            .position(|c| c.id == card_id)
        else {
            return;
        };
        if src_list_idx == target_pos && before == Some(card_id) {
            return;
        }
        let card = self.lists[src_list_idx].cards.remove(src_card_idx);
        let insert_at = before
            .and_then(|before_id| {
                self.lists[target_pos]
                    .cards
                    .iter()
                    .position(|c| c.id == before_id)
            })
            .unwrap_or(self.lists[target_pos].cards.len());
        self.lists[target_pos].cards.insert(insert_at, card);
        self.focus = Focus {
            list: Some(to_list),
            card: Some(card_id),
        };
    }

    pub(crate) fn save_dialog(&mut self, dialog: Dialog) {
        self.dirty = true;
        match dialog {
            Dialog::NewList { title, color, .. } => {
                let id = ListId(self.next_id);
                self.next_id += 1;
                let title = normalize_title(&title, "Untitled list");
                self.lists.push(List {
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
            Dialog::EditList {
                list, title, color, ..
            } => {
                if let Some(l) = self.lists.iter_mut().find(|l| l.id == list) {
                    let fallback = l.title.clone();
                    l.title = normalize_title(&title, &fallback);
                    l.color = color;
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
                if let Some(l) = self.lists.iter_mut().find(|l| l.id == list) {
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
            Dialog::EditCard {
                card,
                title,
                description,
                color,
                ..
            } => {
                let mut found_list = None;
                for list in &mut self.lists {
                    if let Some(c) = list.cards.iter_mut().find(|c| c.id == card) {
                        let fallback = c.title.clone();
                        c.title = normalize_title(&title, &fallback);
                        c.description = description;
                        c.color = color;
                        found_list = Some(list.id);
                        break;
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
