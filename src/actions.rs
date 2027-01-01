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
            UiAction::StartNewBoard => {
                self.sidebar_collapsed = false;
                self.creating_board = Some(String::new());
                self.new_board_focus = true;
                self.inline_edit = None;
            }
            UiAction::CreateBoard { title } => {
                self.create_board(&title);
            }
            UiAction::SelectBoard(id) => {
                self.select_board(id);
            }
            UiAction::RequestDeleteBoard(id) => {
                self.request_delete_board(id);
            }
            UiAction::DeleteBoard(id) => {
                self.delete_board(id);
            }
            UiAction::OpenNewList => {
                if self.current_board_id.is_none() {
                    return;
                }
                self.dialog = Some(Dialog::NewList {
                    title: String::new(),
                    color: PaletteColor::Blue,
                    focus_title: true,
                });
            }
            UiAction::OpenNewListInline => {
                if self.current_board_id.is_none() {
                    return;
                }
                self.dialog = None;
                self.inline_edit = Some(InlineEdit::NewList {
                    text: String::new(),
                    focus: true,
                });
            }
            UiAction::CreateListInline { title } => {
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
            }
            UiAction::OpenEditList(id) => self.open_edit_list(id),
            UiAction::OpenEditListTitle(id) => self.open_edit_list_title(id),
            UiAction::OpenNewCard(list) => {
                if self.list_index(list).is_none() {
                    return;
                }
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
                if let Some(lists) = self.current_lists_mut() {
                    if let Some(target) = lists.iter_mut().find(|l| l.id == list) {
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
                if let Some(lists) = self.current_lists_mut() {
                    for list in lists {
                        if let Some(card) = list.cards.iter_mut().find(|c| c.id == card) {
                            card.color = color;
                            self.dirty = true;
                            break;
                        }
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
                if let Some(lists) = self.current_lists_mut() {
                    if let Some(list) = lists.iter_mut().find(|l| l.id == list) {
                        let fallback = list.title.clone();
                        list.title = normalize_title(&text, &fallback);
                        self.dirty = true;
                    }
                }
            }
            UiAction::CommitInlineCardTitle { card, text } => {
                if let Some(lists) = self.current_lists_mut() {
                    for list in lists {
                        if let Some(card) = list.cards.iter_mut().find(|c| c.id == card) {
                            let fallback = card.title.clone();
                            card.title = normalize_title(&text, &fallback);
                            self.dirty = true;
                            break;
                        }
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
}
