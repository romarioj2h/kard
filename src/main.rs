#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod markdown;
mod storage;
mod theme;

use std::collections::HashSet;
use std::path::Path;

use eframe::egui::scroll_area::{DragScroll, ScrollSource};
use eframe::egui::{
    self, Align, Align2, Button, CentralPanel, Color32, Context, CursorIcon, DragAndDrop, FontId,
    Frame, Id, Key, Label, LayerId, Layout, Margin, Modifiers, Order, Panel, Pos2, Rect, Response,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, pos2, text::LayoutJob,
    text::TextFormat, vec2,
};
use eframe::epaint::Shadow;
use eframe::{App, NativeOptions};
use markdown::{MarkdownEditorState, markdown_editor};
use serde::{Deserialize, Serialize};
use theme::*;

const LIST_WIDTH: f32 = 320.0;
const FOOTER_HEIGHT: f32 = 38.0;
const CARD_INSET: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum PaletteColor {
    Slate,
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}

impl PaletteColor {
    const ALL: [Self; 9] = [
        Self::Slate,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Teal,
        Self::Blue,
        Self::Purple,
        Self::Pink,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Slate => "Slate",
            Self::Red => "Coral",
            Self::Orange => "Amber",
            Self::Yellow => "Honey",
            Self::Green => "Forest",
            Self::Teal => "Teal",
            Self::Blue => "Ocean",
            Self::Purple => "Plum",
            Self::Pink => "Rose",
        }
    }

    fn accent(self) -> Color32 {
        match self {
            Self::Slate => Color32::from_rgb(0x7C, 0x8A, 0x84),
            Self::Red => ACCENT,
            Self::Orange => Color32::from_rgb(0xE0, 0x96, 0x45),
            Self::Yellow => Color32::from_rgb(0xD4, 0xAA, 0x3C),
            Self::Green => SUCCESS,
            Self::Teal => Color32::from_rgb(0x2B, 0x8C, 0x82),
            Self::Blue => Color32::from_rgb(0x3F, 0x7C, 0xAC),
            Self::Purple => Color32::from_rgb(0x7A, 0x6A, 0xAE),
            Self::Pink => Color32::from_rgb(0xC7, 0x65, 0x8A),
        }
    }

    fn soft(self) -> Color32 {
        match self {
            Self::Slate => CARD,
            Self::Red => Color32::from_rgb(0xFC, 0xEF, 0xE9),
            Self::Orange => Color32::from_rgb(0xFC, 0xF4, 0xE6),
            Self::Yellow => Color32::from_rgb(0xFB, 0xF6, 0xE4),
            Self::Green => SUCCESS_SOFT,
            Self::Teal => Color32::from_rgb(0xE4, 0xF3, 0xF1),
            Self::Blue => Color32::from_rgb(0xE8, 0xF1, 0xF8),
            Self::Purple => Color32::from_rgb(0xEF, 0xEC, 0xF8),
            Self::Pink => Color32::from_rgb(0xF9, 0xEC, 0xF1),
        }
    }

    fn card_bg(self) -> Color32 {
        self.soft()
    }

    fn border(self) -> Color32 {
        if self == Self::Slate {
            BORDER
        } else {
            mix(self.soft(), self.accent(), 0.30)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct ListId(u64);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct CardId(u64);

#[derive(Clone, Serialize, Deserialize)]
struct Card {
    id: CardId,
    title: String,
    description: String,
    color: PaletteColor,
}

#[derive(Clone, Serialize, Deserialize)]
struct List {
    id: ListId,
    title: String,
    color: PaletteColor,
    cards: Vec<Card>,
}

const STATE_VERSION: u32 = 1;
const ARCHIVE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct PersistedState {
    version: u32,
    next_id: u64,
    lists: Vec<List>,
}

#[derive(Clone, Serialize, Deserialize)]
struct ArchivedCard {
    id: CardId,
    title: String,
    description: String,
    color: PaletteColor,
    list_id: ListId,
    list_title: String,
    list_color: PaletteColor,
}

#[derive(Serialize, Deserialize)]
struct ArchiveState {
    version: u32,
    cards: Vec<ArchivedCard>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
struct Focus {
    list: Option<ListId>,
    card: Option<CardId>,
}

#[derive(Clone)]
enum InlineEdit {
    CardTitle {
        card: CardId,
        text: String,
        focus: bool,
    },
    ListTitle {
        list: ListId,
        text: String,
        focus: bool,
    },
    NewCard {
        list: ListId,
        text: String,
        focus: bool,
    },
}

enum Dialog {
    NewList {
        title: String,
        color: PaletteColor,
        focus_title: bool,
    },
    EditList {
        list: ListId,
        title: String,
        color: PaletteColor,
        focus_title: bool,
    },
    NewCard {
        list: ListId,
        title: String,
        description: String,
        editor: MarkdownEditorState,
        color: PaletteColor,
        focus_title: bool,
    },
    EditCard {
        card: CardId,
        title: String,
        description: String,
        editor: MarkdownEditorState,
        color: PaletteColor,
        focus_title: bool,
    },
}

impl Dialog {
    fn markdown_editor_mut(&mut self) -> Option<&mut MarkdownEditorState> {
        match self {
            Dialog::NewCard { editor, .. } | Dialog::EditCard { editor, .. } => Some(editor),
            _ => None,
        }
    }
}

#[derive(PartialEq, Eq)]
enum DialogResult {
    Keep,
    Save,
    Cancel,
}

enum UiAction {
    SetFocus { list: ListId, card: Option<CardId> },
    OpenNewList,
    OpenEditList(ListId),
    OpenEditListTitle(ListId),
    OpenNewCard(ListId),
    OpenNewCardInline(ListId),
    CreateCardInline { list: ListId, title: String },
    OpenEditCard(CardId),
    OpenEditCardTitle(CardId),
    DeleteList(ListId),
    DeleteCard(CardId),
    ArchiveCard(CardId),
    OpenArchive,
    CloseArchive,
    RestoreArchivedCard(CardId),
    DeleteArchivedCard(CardId),
    SetCardColor { card: CardId, color: PaletteColor },
    MoveCardToList { card: CardId, to_list: ListId },
    CommitInlineListTitle { list: ListId, text: String },
    CommitInlineCardTitle { card: CardId, text: String },
}

#[derive(Clone, Copy)]
struct CardDrag {
    card: CardId,
    from_list: ListId,
}

struct KardApp {
    lists: Vec<List>,
    next_id: u64,
    focus: Focus,
    inline_edit: Option<InlineEdit>,
    dialog: Option<Dialog>,
    archive: Vec<ArchivedCard>,
    archive_open: bool,
    archive_editor: MarkdownEditorState,
    dirty: bool,
    archive_dirty: bool,
    persistence_enabled: bool,
}

impl KardApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        install_style(&cc.egui_ctx);
        configure_style(&cc.egui_ctx);
        install_linux_desktop_integration();
        let mut app = Self::load_persisted().unwrap_or_else(Self::seeded);
        app.archive = Self::load_archive_persisted();
        app.persistence_enabled = true;
        app
    }

    fn load_persisted() -> Option<Self> {
        Self::load_from_path(&storage::state_path())
    }

    fn load_from_path(path: &Path) -> Option<Self> {
        storage::load_json_with_backup::<PersistedState>(path, |state| {
            state.version >= 1 && state.version <= STATE_VERSION
        })
        .map(Self::from_persisted)
    }

    fn load_archive_persisted() -> Vec<ArchivedCard> {
        Self::load_archive_from_path(&storage::archive_path())
    }

    fn load_archive_from_path(path: &Path) -> Vec<ArchivedCard> {
        storage::load_json_with_backup::<ArchiveState>(path, |state| {
            state.version >= 1 && state.version <= ARCHIVE_VERSION
        })
        .map(|state| state.cards)
        .unwrap_or_default()
    }

    fn from_persisted(mut persisted: PersistedState) -> Self {
        let mut next_id = persisted.next_id.max(1);
        let mut seen_ids = HashSet::new();
        for list in &mut persisted.lists {
            if list.id.0 == 0 || !seen_ids.insert(list.id.0) {
                list.id = ListId(next_id);
                next_id = next_id.saturating_add(1);
                seen_ids.insert(list.id.0);
            }
            next_id = next_id.max(list.id.0.saturating_add(1));
            for card in &mut list.cards {
                if card.id.0 == 0 || !seen_ids.insert(card.id.0) {
                    card.id = CardId(next_id);
                    next_id = next_id.saturating_add(1);
                    seen_ids.insert(card.id.0);
                }
                next_id = next_id.max(card.id.0.saturating_add(1));
            }
        }
        let focus = match persisted.lists.first() {
            Some(list) => Focus {
                list: Some(list.id),
                card: list.cards.first().map(|card| card.id),
            },
            None => Focus::default(),
        };
        Self {
            lists: persisted.lists,
            next_id,
            focus,
            inline_edit: None,
            dialog: None,
            archive: Vec::new(),
            archive_open: false,
            archive_editor: MarkdownEditorState::default(),
            dirty: false,
            archive_dirty: false,
            persistence_enabled: false,
        }
    }

    fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let persisted = PersistedState {
            version: STATE_VERSION,
            next_id: self.next_id,
            lists: self.lists.clone(),
        };
        storage::save_json_with_backup(path, &persisted)
    }

    fn save_archive_to_path(&self, path: &Path) -> Result<(), String> {
        let archive = ArchiveState {
            version: ARCHIVE_VERSION,
            cards: self.archive.clone(),
        };
        storage::save_json_with_backup(path, &archive)
    }

    fn save_persisted(&mut self) {
        if !self.persistence_enabled {
            self.dirty = false;
            return;
        }
        let path = storage::state_path();
        if let Err(err) = self.save_to_path(&path) {
            eprintln!("Kard: could not save state to {}: {err}", path.display());
        }
        self.dirty = false;
    }

    fn save_archive_persisted(&mut self) {
        if !self.persistence_enabled {
            self.archive_dirty = false;
            return;
        }
        let path = storage::archive_path();
        if let Err(err) = self.save_archive_to_path(&path) {
            eprintln!("Kard: could not save archive to {}: {err}", path.display());
        }
        self.archive_dirty = false;
    }

    fn seeded() -> Self {
        let mut app = Self {
            lists: Vec::new(),
            next_id: 1,
            focus: Focus::default(),
            inline_edit: None,
            dialog: None,
            archive: Vec::new(),
            archive_open: false,
            archive_editor: MarkdownEditorState::default(),
            dirty: false,
            archive_dirty: false,
            persistence_enabled: false,
        };

        let todo = app.seed_list("To Do", PaletteColor::Blue);
        let doing = app.seed_list("In Progress", PaletteColor::Orange);
        let done = app.seed_list("Done", PaletteColor::Green);

        let first = app.seed_card(
            todo,
            "Plan project",
            "**Define** the goal\n- *Break* it into tasks\n- Use `markdown` in descriptions",
            PaletteColor::Slate,
        );

        app.seed_card(
            todo,
            "Buy groceries",
            "Milk, eggs, bread, and coffee",
            PaletteColor::Orange,
        );

        app.seed_card(
            doing,
            "Build the board UI",
            "Lists, cards, drag & drop, keyboard navigation.\n\n**Almost done!**",
            PaletteColor::Blue,
        );

        app.seed_card(
            done,
            "Set up Rust project",
            "`cargo run` launches the app.",
            PaletteColor::Green,
        );

        app.focus = Focus {
            list: Some(todo),
            card: Some(first),
        };
        app
    }

    fn seed_list(&mut self, title: &str, color: PaletteColor) -> ListId {
        let id = ListId(self.next_id);
        self.next_id += 1;
        self.lists.push(List {
            id,
            title: title.to_owned(),
            color,
            cards: Vec::new(),
        });
        id
    }

    fn seed_card(
        &mut self,
        list: ListId,
        title: &str,
        description: &str,
        color: PaletteColor,
    ) -> CardId {
        let id = CardId(self.next_id);
        self.next_id += 1;
        if let Some(list) = self.lists.iter_mut().find(|l| l.id == list) {
            list.cards.push(Card {
                id,
                title: title.to_owned(),
                description: description.to_owned(),
                color,
            });
        }
        id
    }

    fn list_index(&self, id: ListId) -> Option<usize> {
        self.lists.iter().position(|l| l.id == id)
    }

    fn locate_card(&self, card_id: CardId) -> Option<(ListId, &Card)> {
        for list in &self.lists {
            if let Some(card) = list.cards.iter().find(|c| c.id == card_id) {
                return Some((list.id, card));
            }
        }
        None
    }

    fn normalize_focus(&mut self) {
        if self.lists.is_empty() {
            self.focus = Focus::default();
            return;
        }
        let Some(list_idx) = self.focus.list.and_then(|id| self.list_index(id)) else {
            self.focus = Focus {
                list: Some(self.lists[0].id),
                card: None,
            };
            return;
        };
        if let Some(card_id) = self.focus.card {
            if !self.lists[list_idx].cards.iter().any(|c| c.id == card_id) {
                self.focus.card = None;
            }
        }
    }

    fn handle_keyboard(&mut self, ctx: &Context) -> bool {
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

    fn open_edit_list(&mut self, list_id: ListId) {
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

    fn open_edit_card(&mut self, card_id: CardId) {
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

    fn open_edit_list_title(&mut self, list_id: ListId) {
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

    fn open_edit_card_title(&mut self, card_id: CardId) {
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

    fn apply_actions(&mut self, actions: Vec<UiAction>) {
        for action in actions {
            self.apply_action(action);
        }
    }

    fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::SetFocus { list, card } => {
                self.focus = Focus {
                    list: Some(list),
                    card,
                };
            }
            UiAction::OpenNewList => {
                self.dialog = Some(Dialog::NewList {
                    title: String::new(),
                    color: PaletteColor::Blue,
                    focus_title: true,
                });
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
        }
    }

    fn delete_card(&mut self, card_id: CardId) {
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

    fn archive_card(&mut self, card_id: CardId) {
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

    fn restore_archived_card(&mut self, archived_id: CardId) {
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

    fn delete_archived_card(&mut self, archived_id: CardId) {
        let before = self.archive.len();
        self.archive.retain(|card| card.id != archived_id);
        if self.archive.len() != before {
            self.archive_dirty = true;
        }
    }

    fn delete_list(&mut self, list_id: ListId) {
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

    fn move_card(&mut self, card_id: CardId, to_list: ListId) {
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

    fn save_dialog(&mut self, dialog: Dialog) {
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

impl Drop for KardApp {
    fn drop(&mut self) {
        if self.dirty {
            self.save_persisted();
        }
        if self.archive_dirty {
            self.save_archive_persisted();
        }
    }
}

fn install_linux_desktop_integration() {
    if !cfg!(target_os = "linux") {
        return;
    }
    let Ok(icon_png) = theme::app_icon_png(256) else {
        return;
    };
    let data_home = storage::data_home();
    let icon_path = storage::data_dir().join("kard.png");
    if let Err(err) = write_if_changed(&icon_path, &icon_png) {
        eprintln!("Kard: could not write app icon: {err}");
    }
    let hicolor_path = data_home
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps")
        .join("kard.png");
    let _ = write_if_changed(&hicolor_path, &icon_png);

    let exec_path = std::env::current_exe().unwrap_or_else(|_| "kard".into());
    let desktop_path = data_home.join("applications").join("kard.desktop");
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Kard\nComment=Lists & cards\nExec={}\nIcon={}\nTerminal=false\nCategories=Office;Utility;\nStartupWMClass=kard\n",
        desktop_quote(&exec_path.to_string_lossy()),
        icon_path.to_string_lossy()
    );
    if let Err(err) = write_if_changed(&desktop_path, desktop.as_bytes()) {
        eprintln!("Kard: could not write desktop entry: {err}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Ok(metadata) = std::fs::metadata(&desktop_path) {
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o755);
            let _ = std::fs::set_permissions(&desktop_path, permissions);
        }
    }
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(existing) = std::fs::read(path) {
        if existing == bytes {
            return Ok(());
        }
    }
    storage::atomic_write(path, bytes)
}

fn desktop_quote(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$");
    format!("\"{escaped}\"")
}

fn normalize_title(input: &str, fallback: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed.to_owned()
    }
}

impl App for KardApp {
    fn raw_input_hook(&mut self, ctx: &Context, raw_input: &mut egui::RawInput) {
        if let Some(dialog) = self.dialog.as_mut() {
            if let Some(editor) = dialog.markdown_editor_mut() {
                markdown::handle_paste_input(ctx, raw_input, editor);
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.normalize_focus();

        let mut scroll_to_focus = false;
        if self.dialog.is_none() && self.inline_edit.is_none() && !self.archive_open {
            scroll_to_focus = self.handle_keyboard(&ctx);
        }

        let mut actions = Vec::new();
        let mut inline_edit = self.inline_edit.take();

        Panel::bottom("board_footer")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(BG).inner_margin(Margin {
                left: 32,
                right: 28,
                top: 0,
                bottom: 8,
            }))
            .show(ui, |ui| {
                let width = ui.available_width();
                render_footer(ui, &self.lists, width);
            });

        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin {
                left: 32,
                right: 28,
                top: 18,
                bottom: 0,
            }))
            .show(ui, |ui| {
                render_main(
                    ui,
                    &self.lists,
                    self.archive.len(),
                    self.focus,
                    &mut actions,
                    &mut inline_edit,
                    scroll_to_focus,
                );
            });

        self.inline_edit = inline_edit;
        self.apply_actions(actions);
        self.normalize_focus();

        if let Some(mut dialog) = self.dialog.take() {
            let result = show_dialog(&ctx, &mut dialog);
            match result {
                DialogResult::Keep => self.dialog = Some(dialog),
                DialogResult::Save => self.save_dialog(dialog),
                DialogResult::Cancel => {}
            }
        }
        if self.archive_open {
            if let Some(action) = show_archive_modal(&ctx, &self.archive, &mut self.archive_editor)
            {
                self.apply_action(action);
            }
        }
        self.normalize_focus();
        if self.dirty {
            self.save_persisted();
        }
        if self.archive_dirty {
            self.save_archive_persisted();
        }
    }
}

fn configure_style(ctx: &Context) {
    ctx.all_styles_mut(|style| {
        style.visuals.window_fill = CARD;
        style.visuals.window_stroke = Stroke::new(1.0, BORDER);
        style.visuals.window_shadow = soft_shadow(28);
        style.visuals.popup_shadow = soft_shadow(28);
        style.visuals.window_corner_radius = egui::CornerRadius::same(14);
        style.visuals.menu_corner_radius = egui::CornerRadius::same(12);

        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.weak_bg_fill = FIELD_SOFT;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);

        style.visuals.widgets.hovered.bg_fill = ACCENT_SOFT;
        style.visuals.widgets.hovered.weak_bg_fill = ACCENT_SOFT;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, alpha(ACCENT, 100));
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, INK);

        style.visuals.widgets.active.bg_fill = ACCENT_SOFT;
        style.visuals.widgets.active.weak_bg_fill = ACCENT_SOFT;
        style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, INK);

        style.visuals.widgets.open.bg_fill = FIELD_SOFT;
        style.visuals.widgets.open.weak_bg_fill = FIELD_SOFT;
        style.visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER);
        style.visuals.widgets.open.fg_stroke = Stroke::new(1.0, INK);
    });
}

// ---------------------------------------------------------------------------
// Main area
// ---------------------------------------------------------------------------

fn render_main(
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

fn render_board_header(ui: &mut Ui, width: f32, lists: &[List]) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let left = rect.left() + CARD_INSET;
    let cy = rect.center().y;

    let label_size = paint_tracked(
        &painter,
        Align2::LEFT_CENTER,
        pos2(left, cy),
        "LISTS",
        semibold(9.8),
        Color32::from_rgb(0x8F, 0x99, 0x93),
        1.5,
    );

    let count_text = lists.len().to_string();
    let count_galley = painter.layout_no_wrap(count_text, semibold(10.5), MUTED);
    let badge_w = (count_galley.size().x + 16.0).max(24.0);
    let badge_rect = Rect::from_min_size(
        pos2(left + label_size.x + 9.0, cy - 10.0),
        vec2(badge_w, 20.0),
    );
    painter.rect_filled(badge_rect, 10.0, FIELD_SOFT);
    painter.galley(
        pos2(
            badge_rect.center().x - count_galley.size().x * 0.5,
            badge_rect.center().y - count_galley.size().y * 0.5,
        ),
        count_galley,
        MUTED,
    );

    if width >= 520.0 {
        painter.text(
            pos2(rect.right() - CARD_INSET, cy),
            Align2::RIGHT_CENTER,
            "Drag a card onto another list to move it",
            regular(11.5),
            FAINT,
        );
    }
}

fn render_empty_state(ui: &mut Ui, actions: &mut Vec<UiAction>, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let cx = rect.center().x;
    let block_h = 292.0;
    let top = rect.top() + ((height - block_h) * 0.5).max(0.0) - 6.0;

    {
        let painter = ui.painter_at(rect);
        paint_board_illustration(&painter, pos2(cx, top + 72.0));
        painter.text(
            pos2(cx, top + 170.0),
            Align2::CENTER_CENTER,
            "A clear canvas",
            semibold(20.0),
            INK,
        );
        painter.text(
            pos2(cx, top + 199.0),
            Align2::CENTER_CENTER,
            "Create your first list and start organizing cards.",
            regular(13.5),
            MUTED,
        );
    }

    let label_galley =
        ui.painter()
            .layout_no_wrap("Create your first list".to_owned(), semibold(13.5), WHITE);
    let cta_w = label_galley.size().x + 58.0;
    let cta_rect = Rect::from_center_size(pos2(cx, top + 246.0), vec2(cta_w, 40.0));
    if coral_button(
        ui,
        ui.make_persistent_id("empty_new_list"),
        cta_rect,
        "Create your first list",
        true,
    ) {
        actions.push(UiAction::OpenNewList);
    }
}

fn render_footer(ui: &mut Ui, lists: &[List], width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, FOOTER_HEIGHT), Sense::hover());
    let painter = ui.painter_at(rect);
    let left = rect.left() + CARD_INSET;
    let right = rect.right() - CARD_INSET;

    painter.line_segment(
        [pos2(left, rect.top() + 0.5), pos2(right, rect.top() + 0.5)],
        Stroke::new(1.0, HAIRLINE),
    );

    let cy = rect.top() + 21.0;
    let total_cards: usize = lists.iter().map(|l| l.cards.len()).sum();
    let total_lists = lists.len();
    let message = if total_lists == 0 {
        "No lists yet — create one to begin".to_owned()
    } else {
        format!(
            "{} list{} · {} card{}",
            total_lists,
            if total_lists == 1 { "" } else { "s" },
            total_cards,
            if total_cards == 1 { "" } else { "s" }
        )
    };

    painter.circle_filled(pos2(left + 7.0, cy), 3.0, ACCENT);
    painter.text(
        pos2(left + 17.0, cy),
        Align2::LEFT_CENTER,
        message,
        medium(12.0),
        MUTED,
    );

    if width >= 560.0 {
        painter.text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            "Click a card to edit  ·  Double-click list to add  ·  Right-click a card to archive",
            regular(11.5),
            FAINT,
        );
    }
}

// ---------------------------------------------------------------------------
// Lists and cards
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn render_list_contents(
    ui: &mut Ui,
    list: &List,
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    prev: Option<ListId>,
    next: Option<ListId>,
    scroll_to_focus: bool,
    inner_height: f32,
) {
    let editing_title = matches!(
        inline_edit,
        Some(InlineEdit::ListTitle { list: id, .. }) if *id == list.id
    );

    // Colored top bar gives each list its identity without heavy saturation.
    let (bar_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
    ui.painter().rect_filled(bar_rect, 2.0, list.color.accent());
    ui.add_space(8.0);

    if editing_title {
        let frame = Frame::new()
            .fill(FIELD_SOFT)
            .stroke(Stroke::new(1.0, ACCENT))
            .corner_radius(10)
            .inner_margin(Margin::symmetric(10, 4));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(InlineEdit::ListTitle { text, focus, .. }) = inline_edit.as_mut() {
                let response = ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .font(medium(15.5))
                        .text_color(INK)
                        .margin(Margin::symmetric(2, 2)),
                );
                if *focus {
                    response.request_focus();
                    *focus = false;
                }
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if escape || response.lost_focus() {
                    let value = text.clone();
                    *inline_edit = None;
                    actions.push(UiAction::CommitInlineListTitle {
                        list: list.id,
                        text: value,
                    });
                }
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter()
                .circle_filled(dot_rect.center(), 5.0, list.color.accent());

            let title_response = ui.add(
                Label::new(RichText::new(&list.title).font(semibold(16.0)).color(INK))
                    .sense(Sense::click())
                    .truncate(),
            );
            if title_response.clicked() {
                actions.push(UiAction::SetFocus {
                    list: list.id,
                    card: None,
                });
            }
            title_response.context_menu(|ui| {
                ui.set_min_width(156.0);
                if ui.button("Edit list").clicked() {
                    actions.push(UiAction::OpenEditList(list.id));
                    ui.close();
                }
                if ui.button("Edit title").clicked() {
                    actions.push(UiAction::OpenEditListTitle(list.id));
                    ui.close();
                }
                if ui.button("Add card").clicked() {
                    actions.push(UiAction::OpenNewCard(list.id));
                    ui.close();
                }
                ui.separator();
                if ui.button("Delete list").clicked() {
                    actions.push(UiAction::DeleteList(list.id));
                    ui.close();
                }
            });

            let count_galley =
                ui.painter()
                    .layout_no_wrap(list.cards.len().to_string(), semibold(10.5), MUTED);
            let badge_w = (count_galley.size().x + 16.0).max(24.0);
            let (badge_rect, _) = ui.allocate_exact_size(vec2(badge_w, 20.0), Sense::hover());
            ui.painter().rect_filled(badge_rect, 10.0, FIELD_SOFT);
            ui.painter().galley(
                pos2(
                    badge_rect.center().x - count_galley.size().x * 0.5,
                    badge_rect.center().y - count_galley.size().y * 0.5,
                ),
                count_galley,
                MUTED,
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_button(
                    ui,
                    ui.make_persistent_id(("delete_list", list.id.0)),
                    IconKind::Trash,
                    "Delete this list",
                ) {
                    actions.push(UiAction::DeleteList(list.id));
                }
                if icon_button(
                    ui,
                    ui.make_persistent_id(("edit_list", list.id.0)),
                    IconKind::Pencil,
                    "Edit list title and color",
                ) {
                    actions.push(UiAction::OpenEditList(list.id));
                }
            });
        });
    }

    ui.add_space(8.0);
    let (line_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(line_rect.left(), line_rect.center().y),
            pos2(line_rect.right(), line_rect.center().y),
        ],
        Stroke::new(1.0, HAIRLINE),
    );
    ui.add_space(8.0);

    let body_rect = ui.available_rect_before_wrap();
    let body_response = ui
        .interact(
            body_rect,
            ui.make_persistent_id(("list_body", list.id.0)),
            Sense::click(),
        )
        .on_hover_text("Double-click to add a card");
    if body_response.double_clicked() && inline_edit.is_none() {
        actions.push(UiAction::OpenNewCardInline(list.id));
    }

    let creating_here = matches!(
        inline_edit,
        Some(InlineEdit::NewCard { list: id, .. }) if *id == list.id
    );
    let cards_max_h = (inner_height - 58.0 - 42.0).max(72.0);
    ScrollArea::vertical()
        .id_salt(("cards_scroll", list.id.0))
        .max_height(cards_max_h)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if list.cards.is_empty() && !creating_here {
                render_empty_list_placeholder(ui);
            }
            for card in &list.cards {
                render_card(
                    ui,
                    card,
                    list,
                    prev,
                    next,
                    focus,
                    actions,
                    inline_edit,
                    scroll_to_focus,
                );
                ui.add_space(8.0);
            }
            if creating_here {
                render_inline_new_card(ui, list.id, inline_edit, actions);
            }
        });

    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
        if soft_add_button(
            ui,
            ui.make_persistent_id(("add_card", list.id.0)),
            "Add card",
        ) {
            actions.push(UiAction::OpenNewCard(list.id));
        }
    });
}

fn render_empty_list_placeholder(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 96.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        12.0,
        Color32::from_rgb(0xFB, 0xF8, 0xF3),
        Stroke::new(1.0, HAIRLINE),
        StrokeKind::Inside,
    );
    painter.text(
        pos2(rect.center().x, rect.center().y - 8.0),
        Align2::CENTER_CENTER,
        "Double-click to add a card",
        medium(12.5),
        MUTED,
    );
    painter.text(
        pos2(rect.center().x, rect.center().y + 11.0),
        Align2::CENTER_CENTER,
        "or drag a card here",
        regular(11.0),
        FAINT,
    );
}

fn render_inline_new_card(
    ui: &mut Ui,
    list_id: ListId,
    inline_edit: &mut Option<InlineEdit>,
    actions: &mut Vec<UiAction>,
) {
    let frame = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.5, ACCENT))
        .corner_radius(12)
        .inner_margin(Margin {
            left: 15,
            right: 12,
            top: 10,
            bottom: 10,
        })
        .shadow(Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: alpha(ACCENT, 36),
        });
    let mut requested_scroll = false;
    let frame_response = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        if let Some(InlineEdit::NewCard { text, focus, .. }) = inline_edit.as_mut() {
            let response = ui.add(
                TextEdit::singleline(text)
                    .frame(Frame::NONE)
                    .hint_text("Card title…")
                    .desired_width(f32::INFINITY)
                    .font(semibold(14.5))
                    .text_color(INK)
                    .margin(Margin::symmetric(0, 3)),
            );
            if *focus {
                response.request_focus();
                *focus = false;
                requested_scroll = true;
            }
            let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            if escape {
                *inline_edit = None;
            } else if enter || response.lost_focus() {
                let value = text.trim().to_owned();
                *inline_edit = None;
                if !value.is_empty() {
                    actions.push(UiAction::CreateCardInline {
                        list: list_id,
                        title: value,
                    });
                }
            }
        }
    });
    let rect = frame_response.response.rect;
    paint_card_accent(ui, rect, PaletteColor::Slate.accent());
    if requested_scroll {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
}

#[allow(clippy::too_many_arguments)]
fn render_card(
    ui: &mut Ui,
    card: &Card,
    list: &List,
    prev: Option<ListId>,
    next: Option<ListId>,
    focus: Focus,
    actions: &mut Vec<UiAction>,
    inline_edit: &mut Option<InlineEdit>,
    scroll_to_focus: bool,
) {
    let focused = focus.card == Some(card.id);
    let editing = matches!(
        inline_edit,
        Some(InlineEdit::CardTitle { card: id, .. }) if *id == card.id
    );

    let stroke_color = if focused || editing {
        ACCENT
    } else {
        card.color.border()
    };
    let stroke_width = if focused || editing { 1.5 } else { 1.0 };
    let shadow = if focused {
        Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: alpha(ACCENT, 36),
        }
    } else {
        soft_shadow(12)
    };

    let frame = Frame::new()
        .fill(card.color.card_bg())
        .stroke(Stroke::new(stroke_width, stroke_color))
        .corner_radius(12)
        .inner_margin(Margin {
            left: 15,
            right: 12,
            top: 10,
            bottom: 10,
        })
        .shadow(shadow);

    if editing {
        let frame_response = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(InlineEdit::CardTitle { text, focus, .. }) = inline_edit.as_mut() {
                let response = ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .font(semibold(14.5))
                        .text_color(INK)
                        .margin(Margin::symmetric(0, 3)),
                );
                if *focus {
                    response.request_focus();
                    *focus = false;
                }
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                if escape || response.lost_focus() {
                    let value = text.clone();
                    *inline_edit = None;
                    actions.push(UiAction::CommitInlineCardTitle {
                        card: card.id,
                        text: value,
                    });
                }
            }
        });
        let rect = frame_response.response.rect;
        paint_card_accent(ui, rect, card.color.accent());
        if focused {
            ui.painter().rect_stroke(
                rect.expand(3.0),
                15.0,
                Stroke::new(3.0, alpha(ACCENT, 26)),
                StrokeKind::Outside,
            );
        }
        if scroll_to_focus && focused {
            ui.scroll_to_rect(rect, Some(Align::Center));
        }
        return;
    }

    let scope_response = ui.scope(|ui| {
        let frame_response = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(RichText::new(&card.title).font(semibold(14.5)).color(INK)).wrap());
        });
        paint_card_accent(ui, frame_response.response.rect, card.color.accent());
    });

    let card_rect = scope_response.response.rect;
    let id = Id::new(("card", card.id.0));
    let response = ui
        .interact(card_rect, id, Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.dnd_set_drag_payload(CardDrag {
        card: card.id,
        from_list: list.id,
    });

    if focused {
        ui.painter().rect_stroke(
            card_rect.expand(3.0),
            15.0,
            Stroke::new(3.0, alpha(ACCENT, 26)),
            StrokeKind::Outside,
        );
    }
    let hover = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() && !focused,
        0.12,
    );
    if hover > 0.0 {
        ui.painter().rect_stroke(
            card_rect,
            12.0,
            Stroke::new(
                1.0,
                alpha(
                    mix(card.color.accent(), ACCENT, 0.25),
                    (hover * 150.0) as u8,
                ),
            ),
            StrokeKind::Inside,
        );
    }

    if scroll_to_focus && focused {
        ui.scroll_to_rect(card_rect, Some(Align::Center));
    }

    if response.clicked() {
        actions.push(UiAction::OpenEditCard(card.id));
    }

    if response.dragged() {
        paint_drag_ghost(ui, card);
    }

    response.context_menu(|ui| {
        ui.set_min_width(212.0);
        if ui.button("Edit").clicked() {
            actions.push(UiAction::OpenEditCard(card.id));
            ui.close();
        }
        if ui.button("Edit title").clicked() {
            actions.push(UiAction::OpenEditCardTitle(card.id));
            ui.close();
        }
        ui.separator();
        ui.label(RichText::new("COLOR").font(semibold(9.5)).color(MUTED));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for option in PaletteColor::ALL {
                let selected = card.color == option;
                let (rect, response) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                let response = response
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(option.label());
                let hover = ui.ctx().animate_bool_with_time(
                    response.id.with("hover"),
                    response.hovered(),
                    0.1,
                );
                let painter = ui.painter_at(rect);
                if selected {
                    painter.circle_stroke(rect.center(), 9.2, Stroke::new(1.8, INK));
                } else if hover > 0.0 {
                    painter.circle_stroke(
                        rect.center(),
                        9.0,
                        Stroke::new(1.2, alpha(option.accent(), (hover * 180.0) as u8)),
                    );
                }
                painter.circle_filled(rect.center(), 6.8, option.accent());
                if selected {
                    paint_check(&painter, rect.center() + vec2(0.0, 0.1), 8.0, WHITE, 1.5);
                }
                if response.clicked() {
                    actions.push(UiAction::SetCardColor {
                        card: card.id,
                        color: option,
                    });
                    ui.close();
                }
            }
        });
        ui.separator();
        let left_btn = ui.add_enabled(prev.is_some(), Button::new("Move left"));
        if left_btn.clicked() {
            if let Some(prev) = prev {
                actions.push(UiAction::MoveCardToList {
                    card: card.id,
                    to_list: prev,
                });
            }
            ui.close();
        }
        let right_btn = ui.add_enabled(next.is_some(), Button::new("Move right"));
        if right_btn.clicked() {
            if let Some(next) = next {
                actions.push(UiAction::MoveCardToList {
                    card: card.id,
                    to_list: next,
                });
            }
            ui.close();
        }
        ui.separator();
        if ui.button("Archive").clicked() {
            actions.push(UiAction::ArchiveCard(card.id));
            ui.close();
        }
        if ui.button("Delete").clicked() {
            actions.push(UiAction::DeleteCard(card.id));
            ui.close();
        }
    });
}

fn paint_card_accent(ui: &Ui, rect: Rect, color: Color32) {
    let strip = Rect::from_min_size(
        rect.min + vec2(4.0, 10.0),
        vec2(3.0, (rect.height() - 20.0).max(4.0)),
    );
    ui.painter().rect_filled(strip, 1.5, color);
}

fn paint_drag_ghost(ui: &Ui, card: &Card) {
    let Some(pointer) = ui.ctx().input(|i| i.pointer.interact_pos()) else {
        return;
    };
    let painter = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Tooltip, Id::new("card_drag_ghost")));
    let size = vec2(248.0, 48.0);
    let rect = Rect::from_min_size(pointer + vec2(14.0, 14.0), size);
    painter.add(soft_shadow(30).as_shape(rect, 12.0));
    painter.rect(
        rect,
        12.0,
        card.color.card_bg(),
        Stroke::new(1.5, ACCENT),
        StrokeKind::Inside,
    );
    let accent = Rect::from_min_size(rect.min + vec2(4.0, 10.0), vec2(3.0, rect.height() - 20.0));
    painter.rect_filled(accent, 1.5, card.color.accent());

    let mut title = card.title.clone();
    if title.chars().count() > 30 {
        title = title.chars().take(29).collect::<String>() + "…";
    }
    painter.text(
        rect.left_center() + vec2(16.0, 0.0),
        Align2::LEFT_CENTER,
        title,
        semibold(14.0),
        INK,
    );
}

// ---------------------------------------------------------------------------
// Archive view
// ---------------------------------------------------------------------------

fn show_archive_modal(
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

fn render_archived_card(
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

// ---------------------------------------------------------------------------
// Dialogs
// ---------------------------------------------------------------------------

fn show_dialog(ctx: &Context, dialog: &mut Dialog) -> DialogResult {
    let mut result = DialogResult::Keep;
    let edit_mode = matches!(dialog, Dialog::EditCard { .. } | Dialog::EditList { .. });
    let is_card_dialog = matches!(dialog, Dialog::NewCard { .. } | Dialog::EditCard { .. });
    let save_label = match dialog {
        Dialog::NewList { .. } => "Create list",
        Dialog::EditList { .. } => "Save changes",
        Dialog::NewCard { .. } => "Create card",
        Dialog::EditCard { .. } => "Save changes",
    };
    let viewport = ctx.content_rect();
    let modal_id = Id::new("item_dialog");

    let modal = if is_card_dialog {
        let content_width = (viewport.width() - 48.0).max(320.0);
        let content_height = (viewport.height() - 48.0).max(200.0);
        egui::Modal::new(modal_id)
            .area(egui::Modal::default_area(modal_id).default_size(viewport.size()))
            .frame(Frame::new().fill(CARD).inner_margin(Margin::same(24)))
            .show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    vec2(content_width, content_height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(content_width);
                        let footer_height = 88.0;
                        let body_height = (content_height - footer_height).max(120.0);
                        ScrollArea::vertical()
                            .id_salt("dialog_scroll_body")
                            .max_height(body_height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                show_dialog_content(ui, dialog);
                                ui.add_space(12.0);
                            });
                        ui.add_space(6.0);
                        let (line_rect, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                pos2(line_rect.left(), line_rect.center().y),
                                pos2(line_rect.right(), line_rect.center().y),
                            ],
                            Stroke::new(1.0, HAIRLINE),
                        );
                        ui.add_space(6.0);
                        show_dialog_footer(ui, &mut result, save_label, edit_mode);
                    },
                );
            })
    } else {
        let max_content_height = (viewport.height() - 80.0).max(240.0);
        egui::Modal::new(modal_id)
            .area(
                egui::Modal::default_area(modal_id)
                    .default_size(vec2(520.0 + 48.0, max_content_height + 48.0)),
            )
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(18)
                    .inner_margin(Margin::same(24))
                    .shadow(soft_shadow(38)),
            )
            .show(ctx, |ui| {
                ui.set_width(520.0);
                ScrollArea::vertical()
                    .max_height(max_content_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        show_dialog_content(ui, dialog);
                        ui.add_space(20.0);
                        show_dialog_footer(ui, &mut result, save_label, edit_mode);
                    });
            })
    };

    if result == DialogResult::Keep {
        let escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if escape {
            result = if edit_mode {
                DialogResult::Save
            } else {
                DialogResult::Cancel
            };
        } else if modal.should_close() {
            result = DialogResult::Cancel;
        }
    }
    result
}

fn show_dialog_content(ui: &mut Ui, dialog: &mut Dialog) {
    match dialog {
        Dialog::NewList {
            title,
            color,
            focus_title,
        } => {
            dialog_heading(ui, "NEW LIST", "Create a list");
            ui.add_space(14.0);
            paint_field_label(ui, "TITLE");
            let response = styled_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(title)
                        .frame(Frame::NONE)
                        .hint_text("List title")
                        .font(regular(14.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(0, 3)),
                )
            });
            if *focus_title {
                response.request_focus();
                *focus_title = false;
            }
            ui.add_space(14.0);
            paint_field_label(ui, &format!("COLOR · {}", color.label().to_uppercase()));
            color_picker(ui, color);
        }
        Dialog::EditList {
            title,
            color,
            focus_title,
            ..
        } => {
            dialog_heading(ui, "LIST", "Edit list");
            ui.add_space(14.0);
            paint_field_label(ui, "TITLE");
            let response = styled_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(title)
                        .frame(Frame::NONE)
                        .hint_text("List title")
                        .font(regular(14.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(0, 3)),
                )
            });
            if *focus_title {
                response.request_focus();
                *focus_title = false;
            }
            ui.add_space(14.0);
            paint_field_label(ui, &format!("COLOR · {}", color.label().to_uppercase()));
            color_picker(ui, color);
        }
        Dialog::NewCard {
            title,
            description,
            editor,
            color,
            focus_title,
            ..
        } => {
            dialog_heading(ui, "NEW CARD", "Create a card");
            card_form(ui, title, description, editor, color, focus_title);
        }
        Dialog::EditCard {
            title,
            description,
            editor,
            color,
            focus_title,
            ..
        } => {
            dialog_heading(ui, "CARD", "Edit card");
            card_form(ui, title, description, editor, color, focus_title);
        }
    }
}

fn show_dialog_footer(ui: &mut Ui, result: &mut DialogResult, save_label: &str, edit_mode: bool) {
    dialog_buttons(ui, result, save_label);
    if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
        *result = DialogResult::Save;
    }
    ui.add_space(10.0);
    ui.label(
        RichText::new(if edit_mode {
            "Ctrl+Enter or Esc saves"
        } else {
            "Ctrl+Enter saves  ·  Esc cancels"
        })
        .font(regular(11.5))
        .color(FAINT),
    );
}

fn dialog_heading(ui: &mut Ui, overline: &str, title: &str) {
    ui.label(
        RichText::new(overline)
            .font(semibold(10.0))
            .color(ACCENT_TEXT),
    );
    ui.label(RichText::new(title).font(bold(24.0)).color(INK));
}

fn paint_field_label(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
    paint_tracked(
        &ui.painter_at(rect),
        Align2::LEFT_CENTER,
        pos2(rect.left(), rect.center().y),
        text,
        semibold(9.5),
        MUTED,
        1.3,
    );
    ui.add_space(4.0);
}

fn styled_field(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> Response) -> Response {
    let frame = Frame::new()
        .fill(Color32::from_rgb(0xFB, 0xF9, 0xF6))
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(12, 8));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui)
    });
    let response = inner.inner;
    if response.has_focus() {
        let rect = inner.response.rect;
        ui.painter().rect_stroke(
            rect.expand(3.0),
            15.0,
            Stroke::new(3.0, alpha(ACCENT, 26)),
            StrokeKind::Outside,
        );
        ui.painter()
            .rect_stroke(rect, 12.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
    }
    response
}

fn card_form(
    ui: &mut Ui,
    title: &mut String,
    description: &mut String,
    editor: &mut MarkdownEditorState,
    color: &mut PaletteColor,
    focus_title: &mut bool,
) {
    ui.add_space(14.0);
    paint_field_label(ui, "TITLE");
    let response = styled_field(ui, |ui| {
        ui.add(
            TextEdit::singleline(title)
                .frame(Frame::NONE)
                .hint_text("Card title")
                .font(regular(14.5))
                .text_color(INK)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(0, 3)),
        )
    });
    if *focus_title {
        response.request_focus();
        *focus_title = false;
    }

    ui.add_space(12.0);
    paint_field_label(ui, "DESCRIPTION · MARKDOWN");
    markdown_editor(ui, description, editor);

    ui.add_space(12.0);
    paint_field_label(ui, &format!("COLOR · {}", color.label().to_uppercase()));
    color_picker(ui, color);
}

fn color_picker(ui: &mut Ui, color: &mut PaletteColor) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for option in PaletteColor::ALL {
            let selected = *color == option;
            let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
            let response = response
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(option.label());
            let hover =
                ui.ctx()
                    .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.1);
            let painter = ui.painter_at(rect);
            if selected {
                painter.circle_stroke(rect.center(), 15.5, Stroke::new(2.0, INK));
            } else if hover > 0.0 {
                painter.circle_stroke(
                    rect.center(),
                    15.0,
                    Stroke::new(1.5, alpha(option.accent(), (hover * 170.0) as u8)),
                );
            }
            painter.circle_filled(rect.center(), 11.5, option.accent());
            if selected {
                paint_check(&painter, rect.center() + vec2(0.0, 0.2), 12.5, WHITE, 2.0);
            }
            if response.clicked() {
                *color = option;
            }
        }
    });
}

fn dialog_buttons(ui: &mut Ui, result: &mut DialogResult, save_label: &str) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (save_rect, _) = ui.allocate_exact_size(vec2(128.0, 38.0), Sense::hover());
            if pill_button(
                ui,
                ui.make_persistent_id("dialog_save"),
                save_rect,
                save_label,
                true,
                true,
            ) {
                *result = DialogResult::Save;
            }
            ui.add_space(6.0);
            let (cancel_rect, _) = ui.allocate_exact_size(vec2(88.0, 38.0), Sense::hover());
            if pill_button(
                ui,
                ui.make_persistent_id("dialog_cancel"),
                cancel_rect,
                "Cancel",
                false,
                true,
            ) {
                *result = DialogResult::Cancel;
            }
        });
    });
}

// ---------------------------------------------------------------------------
// Small widgets and painting helpers
// ---------------------------------------------------------------------------

enum IconKind {
    Pencil,
    Trash,
}

fn icon_button(ui: &mut Ui, id: Id, kind: IconKind, tooltip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.1);
    let painter = ui.painter_at(rect);
    if hover > 0.0 {
        painter.circle_filled(
            rect.center(),
            13.0,
            alpha(FIELD_SOFT, (hover * 255.0).round() as u8),
        );
    }
    match kind {
        IconKind::Pencil => {
            let color = mix(FAINT, ACCENT_TEXT, hover);
            paint_pencil(&painter, rect.center(), 15.0, color, 1.4);
        }
        IconKind::Trash => {
            let color = mix(FAINT, DANGER, hover);
            paint_trash(&painter, rect.center(), 15.0, color, 1.35);
        }
    }
    response.clicked()
}

fn soft_add_button(ui: &mut Ui, id: Id, label: &str) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter_at(rect);
    let fill = if pressed {
        mix(FIELD_SOFT, ACCENT_SOFT, 0.8)
    } else {
        mix(FIELD_SOFT, ACCENT_SOFT, hover)
    };
    painter.rect_filled(rect, 10.0, fill);
    let color = mix(MUTED, ACCENT_TEXT, hover);
    let galley = painter.layout_no_wrap(label.to_owned(), medium(12.5), color);
    let content_w = galley.size().x + 20.0;
    let start_x = rect.center().x - content_w * 0.5;
    paint_plus(
        &painter,
        pos2(start_x + 5.0, rect.center().y),
        10.0,
        color,
        1.7,
    );
    painter.galley(
        pos2(start_x + 20.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    response.clicked()
}

fn coral_button(ui: &mut Ui, id: Id, rect: Rect, label: &str, plus: bool) -> bool {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter();
    let radius = rect.height() * 0.5;
    if hover > 0.0 {
        painter.add(
            Shadow {
                offset: [0, 4],
                blur: 16,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(232, 112, 75, (hover * 70.0).round() as u8),
            }
            .as_shape(rect, radius),
        );
    }
    let fill = if pressed {
        ACCENT_PRESSED
    } else {
        mix(ACCENT, ACCENT_HOVER, hover)
    };
    painter.rect_filled(rect, radius, fill);

    let galley = painter.layout_no_wrap(label.to_owned(), semibold(13.5), WHITE);
    let content_w = galley.size().x + if plus { 24.0 } else { 0.0 };
    let start_x = rect.center().x - content_w * 0.5;
    if plus {
        paint_plus(
            painter,
            pos2(start_x + 6.0, rect.center().y),
            11.0,
            WHITE,
            1.8,
        );
    }
    let text_x = if plus {
        start_x + 22.0
    } else {
        rect.center().x - galley.size().x * 0.5
    };
    painter.galley(
        pos2(text_x, rect.center().y - galley.size().y * 0.5),
        galley,
        WHITE,
    );
    response.clicked()
}

fn pill_button(ui: &mut Ui, id: Id, rect: Rect, label: &str, primary: bool, enabled: bool) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(id.with("hover"), enabled && response.hovered(), 0.1);
    let pressed = enabled && response.is_pointer_button_down_on();
    let painter = ui.painter();

    let (fill, text_color, stroke) = if primary {
        if !enabled {
            (FIELD_SOFT, FAINT, Stroke::NONE)
        } else if pressed {
            (ACCENT_PRESSED, WHITE, Stroke::NONE)
        } else {
            (mix(ACCENT, ACCENT_HOVER, hover), WHITE, Stroke::NONE)
        }
    } else {
        let fill = mix(CARD, FIELD_SOFT, hover);
        let text_color = mix(MUTED, INK, hover);
        let stroke = Stroke::new(1.0, mix(BORDER, BORDER_STRONG, hover));
        (fill, text_color, stroke)
    };

    if primary && enabled && hover > 0.0 {
        painter.add(
            Shadow {
                offset: [0, 3],
                blur: 12,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(232, 112, 75, (hover * 52.0).round() as u8),
            }
            .as_shape(rect, 11.0),
        );
    }
    painter.rect(rect, 11.0, fill, stroke, StrokeKind::Inside);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        semibold(12.5),
        text_color,
    );

    enabled && response.clicked()
}

fn paint_board_logo(painter: &egui::Painter, center: Pos2, size: f32) {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    painter.rect_filled(rect, size * 0.29, ACCENT);
    let highlight = Rect::from_min_max(
        rect.min + Vec2::splat(size * 0.08),
        pos2(rect.max.x - size * 0.08, center.y - size * 0.02),
    );
    painter.rect_filled(highlight, size * 0.22, alpha(ACCENT_LIGHT, 70));

    let bar_w = size * 0.13;
    let gap = size * 0.085;
    let total_w = bar_w * 3.0 + gap * 2.0;
    let start_x = center.x - total_w * 0.5;
    let heights = [0.42, 0.32, 0.24];
    for (i, factor) in heights.into_iter().enumerate() {
        let h = size * factor;
        let x = start_x + i as f32 * (bar_w + gap);
        let bar = Rect::from_min_size(pos2(x, center.y - h * 0.5), vec2(bar_w, h));
        painter.rect_filled(bar, bar_w * 0.45, SIDEBAR);
    }
}

fn paint_board_illustration(painter: &egui::Painter, center: Pos2) {
    painter.circle_filled(center, 64.0, Color32::from_rgb(0xFA, 0xE7, 0xDD));
    painter.circle_stroke(center, 70.0, Stroke::new(1.0, alpha(ACCENT, 26)));

    paint_plus(
        painter,
        center + vec2(58.0, -48.0),
        8.0,
        alpha(ACCENT, 210),
        1.8,
    );
    painter.circle_stroke(
        center + vec2(-60.0, 38.0),
        4.0,
        Stroke::new(1.5, alpha(ACCENT, 130)),
    );
    painter.circle_filled(center + vec2(64.0, 28.0), 2.5, alpha(ACCENT, 120));

    let columns = [
        (-34.0, 0.0, 74.0, PaletteColor::Blue),
        (0.0, -8.0, 90.0, PaletteColor::Orange),
        (34.0, 6.0, 62.0, PaletteColor::Green),
    ];
    for (dx, dy, h, color) in columns {
        let rect = Rect::from_center_size(center + vec2(dx, dy), vec2(28.0, h));
        painter.add(soft_shadow(16).as_shape(rect, 8.0));
        painter.rect(
            rect,
            8.0,
            CARD,
            Stroke::new(1.0, BORDER),
            StrokeKind::Inside,
        );
        let bar = Rect::from_min_size(rect.min + vec2(6.0, 7.0), vec2(rect.width() - 12.0, 4.0));
        painter.rect_filled(bar, 2.0, color.accent());
        let mut y = rect.top() + 18.0;
        let lines = ((h as usize - 24) / 14).max(1);
        for i in 0..lines {
            let line_w = if i % 2 == 0 {
                rect.width() - 13.0
            } else {
                rect.width() - 20.0
            };
            painter.rect_filled(
                Rect::from_min_size(pos2(rect.left() + 6.5, y), vec2(line_w - 4.0, 4.0)),
                2.0,
                FIELD_SOFT,
            );
            y += 12.0;
        }
    }
}

fn paint_tracked(
    painter: &egui::Painter,
    anchor: Align2,
    pos: Pos2,
    text: &str,
    font: FontId,
    color: Color32,
    tracking: f32,
) -> Vec2 {
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: font,
            color,
            extra_letter_spacing: tracking,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let size = galley.size();
    let rect = anchor.anchor_size(pos, size);
    painter.galley(rect.min, galley, color);
    size
}

fn main() -> eframe::Result {
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kard — Lists & Cards")
            .with_app_id("kard")
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([920.0, 640.0])
            .with_icon(app_icon()),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Kard",
        options,
        Box::new(|cc| Ok(Box::new(KardApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, RawInput};
    use std::fs;

    fn press(app: &mut KardApp, key: Key) {
        let ctx = Context::default();
        let raw = RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        ctx.begin_pass(raw);
        app.handle_keyboard(&ctx);
        let _ = ctx.end_pass();
    }

    fn card_title(app: &KardApp, id: CardId) -> String {
        app.locate_card(id).map(|(_, c)| c.title.clone()).unwrap()
    }

    #[test]
    fn arrow_keys_navigate_cards_and_lists() {
        let mut app = KardApp::seeded();
        let todo = app.lists[0].id;
        let first_todo = app.lists[0].cards[0].id;
        assert_eq!(
            app.focus,
            Focus {
                list: Some(todo),
                card: Some(first_todo)
            }
        );

        press(&mut app, Key::ArrowRight);
        assert_eq!(
            app.lists[app.list_index(app.focus.list.unwrap()).unwrap()].title,
            "In Progress"
        );
        assert_eq!(
            app.focus.card.map(|id| card_title(&app, id)).as_deref(),
            Some("Build the board UI")
        );

        press(&mut app, Key::ArrowRight);
        assert_eq!(
            app.lists[app.list_index(app.focus.list.unwrap()).unwrap()].title,
            "Done"
        );
        assert_eq!(
            app.focus.card.map(|id| card_title(&app, id)).as_deref(),
            Some("Set up Rust project")
        );

        press(&mut app, Key::ArrowUp);
        assert_eq!(app.focus.card, None);

        press(&mut app, Key::ArrowDown);
        assert!(app.focus.card.is_some());

        press(&mut app, Key::ArrowLeft);
        press(&mut app, Key::ArrowLeft);
        assert_eq!(
            app.lists[app.list_index(app.focus.list.unwrap()).unwrap()].title,
            "To Do"
        );
        assert_eq!(
            app.focus.card.map(|id| card_title(&app, id)).as_deref(),
            Some("Plan project")
        );

        press(&mut app, Key::ArrowDown);
        assert_eq!(
            app.focus.card.map(|id| card_title(&app, id)).as_deref(),
            Some("Buy groceries")
        );
    }

    #[test]
    fn enter_opens_card_editor() {
        let mut app = KardApp::seeded();
        let first = app.lists[0].cards[0].id;
        press(&mut app, Key::Enter);
        match app.dialog {
            Some(Dialog::EditCard { card, .. }) => assert_eq!(card, first),
            _ => panic!("expected edit-card dialog"),
        }
    }

    #[test]
    fn double_click_list_creates_card_inline() {
        let mut app = KardApp::seeded();
        let done = app.lists[2].id;
        let before = app.lists[2].cards.len();

        app.apply_action(UiAction::OpenNewCardInline(done));
        assert!(matches!(
            app.inline_edit,
            Some(InlineEdit::NewCard { list, .. }) if list == done
        ));

        app.apply_action(UiAction::CreateCardInline {
            list: done,
            title: "  Inline card  ".to_string(),
        });
        assert_eq!(app.lists[2].cards.len(), before + 1);
        let new_card = app.lists[2].cards.last().unwrap();
        assert_eq!(new_card.title, "Inline card");
        assert_eq!(new_card.color, PaletteColor::Slate);
        assert_eq!(
            app.focus,
            Focus {
                list: Some(done),
                card: Some(new_card.id)
            }
        );
    }

    #[test]
    fn moving_deleting_and_editing_items() {
        let mut app = KardApp::seeded();
        let todo = app.lists[0].id;
        let doing = app.lists[1].id;
        let card = app.lists[0].cards[1].id;
        let title_before = card_title(&app, card);

        app.apply_action(UiAction::CommitInlineCardTitle {
            card,
            text: "  Renamed card  ".to_string(),
        });
        assert_eq!(card_title(&app, card), "Renamed card");
        assert_ne!(title_before, "Renamed card");

        app.apply_action(UiAction::SetCardColor {
            card,
            color: PaletteColor::Pink,
        });
        assert_eq!(app.locate_card(card).unwrap().1.color, PaletteColor::Pink);

        app.apply_action(UiAction::MoveCardToList {
            card,
            to_list: doing,
        });
        assert_eq!(app.lists[0].cards.len(), 1);
        assert_eq!(app.lists[1].cards.len(), 2);
        assert_eq!(
            app.focus,
            Focus {
                list: Some(doing),
                card: Some(card)
            }
        );

        app.apply_action(UiAction::DeleteCard(card));
        assert_eq!(app.lists[1].cards.len(), 1);
        assert!(app.locate_card(card).is_none());

        app.apply_action(UiAction::DeleteList(todo));
        assert_eq!(app.lists.len(), 2);
        assert!(app.list_index(todo).is_none());
    }

    #[test]
    fn state_roundtrips_through_disk() {
        let mut app = KardApp::seeded();
        let list_id = app.lists[0].id;
        let card_id = app.lists[0].cards[0].id;
        app.apply_action(UiAction::CommitInlineListTitle {
            list: list_id,
            text: "Persisted list".to_string(),
        });
        app.save_dialog(Dialog::EditCard {
            card: card_id,
            title: "Persisted card".to_string(),
            description: "## Saved description\n- item".to_string(),
            editor: MarkdownEditorState::default(),
            color: PaletteColor::Teal,
            focus_title: false,
        });
        assert!(app.dirty);

        let path = std::env::temp_dir().join(format!(
            "kard-state-test-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        app.save_to_path(&path).unwrap();
        let loaded = KardApp::load_from_path(&path).unwrap();
        assert_eq!(loaded.lists.len(), app.lists.len());
        assert_eq!(loaded.lists[0].title, "Persisted list");
        let card = loaded.locate_card(card_id).unwrap().1;
        assert_eq!(card.title, "Persisted card");
        assert_eq!(card.description, "## Saved description\n- item");
        assert_eq!(card.color, PaletteColor::Teal);
        assert_eq!(loaded.next_id, app.next_id);

        assert!(KardApp::load_from_path(&path.with_extension("missing")).is_none());
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(storage::backup_path_for(&path));
    }

    #[test]
    fn state_recovers_from_backup_when_primary_is_corrupt() {
        let path = std::env::temp_dir().join(format!(
            "kard-state-backup-test-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut app = KardApp::seeded();
        let list_id = app.lists[0].id;
        app.apply_action(UiAction::CommitInlineListTitle {
            list: list_id,
            text: "First version".to_string(),
        });
        app.save_to_path(&path).unwrap();
        app.apply_action(UiAction::CommitInlineListTitle {
            list: list_id,
            text: "Second version".to_string(),
        });
        app.save_to_path(&path).unwrap();

        fs::write(&path, b"{ definitely not json").unwrap();
        let loaded = KardApp::load_from_path(&path).unwrap();
        assert_eq!(loaded.lists[0].title, "First version");

        let repaired = fs::read_to_string(&path).unwrap();
        assert!(serde_json::from_str::<PersistedState>(&repaired).is_ok());

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(storage::backup_path_for(&path));
    }

    #[test]
    fn archive_roundtrips_and_restores_cards() {
        let mut app = KardApp::seeded();
        let list_id = app.lists[0].id;
        let card_id = app.lists[0].cards[0].id;
        app.apply_action(UiAction::ArchiveCard(card_id));
        assert!(app.locate_card(card_id).is_none());
        assert_eq!(app.archive.len(), 1);
        assert_eq!(app.archive[0].title, "Plan project");
        assert!(app.dirty && app.archive_dirty);

        let state_path = std::env::temp_dir().join(format!(
            "kard-archive-state-test-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let archive_path = state_path.with_file_name(format!(
            "{}.archive.json",
            state_path.file_stem().unwrap().to_string_lossy()
        ));
        app.save_to_path(&state_path).unwrap();
        app.save_archive_to_path(&archive_path).unwrap();

        let mut loaded = KardApp::load_from_path(&state_path).unwrap();
        loaded.archive = KardApp::load_archive_from_path(&archive_path);
        assert_eq!(loaded.archive.len(), 1);
        assert_eq!(loaded.archive[0].id, card_id);
        assert_eq!(loaded.archive[0].list_id, list_id);
        assert_eq!(loaded.archive[0].description, app.archive[0].description);

        loaded.apply_action(UiAction::RestoreArchivedCard(card_id));
        assert!(loaded.archive.is_empty());
        let restored = loaded.lists[0].cards.last().unwrap();
        assert_eq!(restored.title, "Plan project");
        assert_eq!(loaded.focus.list, Some(list_id));
        assert_eq!(loaded.focus.card, Some(restored.id));

        loaded.apply_action(UiAction::OpenArchive);
        assert!(loaded.archive_open);
        loaded.apply_action(UiAction::CloseArchive);
        assert!(!loaded.archive_open);

        let _ = fs::remove_file(&state_path);
        let _ = fs::remove_file(&archive_path);
        let _ = fs::remove_file(storage::backup_path_for(&state_path));
        let _ = fs::remove_file(storage::backup_path_for(&archive_path));
    }
}
