use std::collections::HashSet;
use std::path::Path;

use crate::desktop::install_linux_desktop_integration;
use crate::markdown::MarkdownEditorState;
use crate::model::*;
use crate::runtime::configure_style;
use crate::storage;
use crate::theme::{install_fonts, install_style};

pub(crate) struct KardApp {
    pub(crate) boards: Vec<Board>,
    pub(crate) current_board_id: Option<BoardId>,
    pub(crate) next_id: u64,
    pub(crate) focus: Focus,
    pub(crate) inline_edit: Option<InlineEdit>,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) archive: Vec<ArchivedCard>,
    pub(crate) archive_open: bool,
    pub(crate) archive_editor: MarkdownEditorState,
    pub(crate) dirty: bool,
    pub(crate) archive_dirty: bool,
    pub(crate) persistence_enabled: bool,
    pub(crate) sidebar_collapsed: bool,
    pub(crate) logo_clicks: u32,
    pub(crate) logo_last_click: f64,
    pub(crate) help_open: bool,
    pub(crate) background_open: bool,
    pub(crate) background_tab: u8,
    pub(crate) background_custom_color: String,
    pub(crate) data_dialog: Option<DataDialog>,
    pub(crate) easter_open: bool,
    pub(crate) scroll_to_focus: bool,
    pub(crate) creating_board: Option<String>,
    pub(crate) new_board_focus: bool,
    pub(crate) pending_delete_board: Option<BoardId>,
}

impl KardApp {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        install_style(&cc.egui_ctx);
        configure_style(&cc.egui_ctx);
        install_linux_desktop_integration();
        let mut app = Self::load_persisted().unwrap_or_else(Self::seeded);
        let mut archive = Self::load_archive_persisted();
        if let Some(board_id) = app.boards.first().map(|board| board.id) {
            let mut changed = false;
            for card in &mut archive {
                if card.board_id.is_none() {
                    card.board_id = Some(board_id);
                    changed = true;
                }
            }
            if changed {
                app.archive_dirty = true;
            }
        }
        app.archive = archive;
        app.persistence_enabled = true;
        app
    }

    pub(crate) fn load_persisted() -> Option<Self> {
        Self::load_from_path(&storage::state_path())
    }

    pub(crate) fn load_from_path(path: &Path) -> Option<Self> {
        storage::load_json_with_backup::<PersistedState>(path, |state| {
            state.version >= 1 && state.version <= STATE_VERSION
        })
        .map(Self::from_persisted)
    }

    pub(crate) fn load_archive_persisted() -> Vec<ArchivedCard> {
        Self::load_archive_from_path(&storage::archive_path())
    }

    pub(crate) fn load_archive_from_path(path: &Path) -> Vec<ArchivedCard> {
        storage::load_json_with_backup::<ArchiveState>(path, |state| {
            state.version >= 1 && state.version <= ARCHIVE_VERSION
        })
        .map(|state| state.cards)
        .unwrap_or_default()
    }

    pub(crate) fn from_persisted(persisted: PersistedState) -> Self {
        let legacy = persisted.version < 3;
        let requested_current = persisted.current_board_id;
        let mut next_id = persisted.next_id.max(1);
        let mut boards = if legacy {
            vec![Board {
                id: BoardId(0),
                title: normalize_title(&persisted.title, &default_workspace_title()),
                background: persisted.background,
                lists: persisted.lists,
            }]
        } else {
            persisted.boards
        };

        let mut seen_ids = HashSet::new();
        for board in &mut boards {
            if board.id.0 == 0 || !seen_ids.insert(board.id.0) {
                board.id = BoardId(next_id);
                next_id = next_id.saturating_add(1);
                seen_ids.insert(board.id.0);
            }
            next_id = next_id.max(board.id.0.saturating_add(1));
            board.title = normalize_title(&board.title, &default_board_title());
            for list in &mut board.lists {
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
        }

        let current_board_id = if boards.is_empty() {
            None
        } else if legacy {
            Some(boards[0].id)
        } else {
            requested_current
                .filter(|id| boards.iter().any(|board| board.id == *id))
                .or_else(|| boards.first().map(|board| board.id))
        };
        let focus = current_board_id
            .and_then(|id| boards.iter().find(|board| board.id == id))
            .and_then(|board| board.lists.first())
            .map(|list| Focus {
                list: Some(list.id),
                card: list.cards.first().map(|card| card.id),
            })
            .unwrap_or_default();

        Self {
            boards,
            current_board_id,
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
            sidebar_collapsed: false,
            logo_clicks: 0,
            logo_last_click: 0.0,
            help_open: false,
            background_open: false,
            background_tab: 0,
            background_custom_color: "#3b82f6".to_owned(),
            data_dialog: None,
            easter_open: false,
            scroll_to_focus: false,
            creating_board: None,
            new_board_focus: false,
            pending_delete_board: None,
        }
    }

    pub(crate) fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let persisted = PersistedState {
            version: STATE_VERSION,
            next_id: self.next_id,
            current_board_id: self.current_board_id,
            boards: self.boards.clone(),
            title: String::new(),
            background: None,
            lists: Vec::new(),
        };
        storage::save_json_with_backup(path, &persisted)
    }

    pub(crate) fn save_archive_to_path(&self, path: &Path) -> Result<(), String> {
        let archive = ArchiveState {
            version: ARCHIVE_VERSION,
            cards: self.archive.clone(),
        };
        storage::save_json_with_backup(path, &archive)
    }

    pub(crate) fn save_persisted(&mut self) {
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

    pub(crate) fn save_archive_persisted(&mut self) {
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

    pub(crate) fn seeded() -> Self {
        let mut app = Self {
            boards: Vec::new(),
            current_board_id: None,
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
            sidebar_collapsed: false,
            logo_clicks: 0,
            logo_last_click: 0.0,
            help_open: false,
            background_open: false,
            background_tab: 0,
            background_custom_color: "#3b82f6".to_owned(),
            data_dialog: None,
            easter_open: false,
            scroll_to_focus: false,
            creating_board: None,
            new_board_focus: false,
            pending_delete_board: None,
        };
        let board_id = BoardId(app.next_id);
        app.next_id += 1;
        app.boards.push(Board {
            id: board_id,
            title: "My Board".to_owned(),
            background: None,
            lists: Vec::new(),
        });
        app.current_board_id = Some(board_id);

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

    pub(crate) fn seed_list(&mut self, title: &str, color: PaletteColor) -> ListId {
        let id = ListId(self.next_id);
        self.next_id += 1;
        if let Some(lists) = self.current_lists_mut() {
            lists.push(List {
                id,
                title: title.to_owned(),
                color,
                cards: Vec::new(),
            });
        }
        id
    }

    pub(crate) fn seed_card(
        &mut self,
        list: ListId,
        title: &str,
        description: &str,
        color: PaletteColor,
    ) -> CardId {
        let id = CardId(self.next_id);
        self.next_id += 1;
        if let Some(lists) = self.current_lists_mut() {
            if let Some(list) = lists.iter_mut().find(|l| l.id == list) {
                list.cards.push(Card {
                    id,
                    title: title.to_owned(),
                    description: description.to_owned(),
                    color,
                });
            }
        }
        id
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
