use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

use crate::markdown::MarkdownEditorState;
use crate::theme::*;

pub(crate) const LIST_WIDTH: f32 = 288.0;

pub(crate) fn default_workspace_title() -> String {
    "Kard".to_owned()
}

pub(crate) fn default_board_title() -> String {
    "Untitled board".to_owned()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(crate) enum PaletteColor {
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
    pub(crate) const ALL: [Self; 9] = [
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

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Slate => "None",
            Self::Red => "Red",
            Self::Orange => "Orange",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
            Self::Teal => "Teal",
            Self::Blue => "Blue",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
        }
    }

    pub(crate) fn accent(self) -> Color32 {
        match self {
            Self::Slate => Color32::from_rgb(0x9C, 0xA3, 0xAF),
            Self::Red => Color32::from_rgb(0xF8, 0x71, 0x71),
            Self::Orange => Color32::from_rgb(0xFB, 0x92, 0x3C),
            Self::Yellow => Color32::from_rgb(0xFA, 0xCC, 0x15),
            Self::Green => Color32::from_rgb(0x4A, 0xDE, 0x80),
            Self::Teal => Color32::from_rgb(0x2D, 0xD4, 0xBF),
            Self::Blue => Color32::from_rgb(0x60, 0xA5, 0xFA),
            Self::Purple => Color32::from_rgb(0xC0, 0x84, 0xFC),
            Self::Pink => Color32::from_rgb(0xF4, 0x72, 0xB6),
        }
    }

    pub(crate) fn soft(self) -> Color32 {
        match self {
            Self::Slate => CARD,
            Self::Red => Color32::from_rgb(0xFE, 0xE2, 0xE2),
            Self::Orange => Color32::from_rgb(0xFF, 0xED, 0xD5),
            Self::Yellow => Color32::from_rgb(0xFE, 0xF9, 0xC3),
            Self::Green => Color32::from_rgb(0xDC, 0xFC, 0xE7),
            Self::Teal => Color32::from_rgb(0xCC, 0xFB, 0xF1),
            Self::Blue => Color32::from_rgb(0xDB, 0xEA, 0xFE),
            Self::Purple => Color32::from_rgb(0xF3, 0xE8, 0xFF),
            Self::Pink => Color32::from_rgb(0xFC, 0xE7, 0xF3),
        }
    }

    pub(crate) fn card_bg(self) -> Color32 {
        self.soft()
    }

    pub(crate) fn border(self) -> Color32 {
        BORDER
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct GradientStop {
    pub(crate) color: String,
    pub(crate) position: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(crate) enum Background {
    Solid {
        color: String,
    },
    Gradient {
        angle: f32,
        stops: Vec<GradientStop>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub(crate) struct BoardId(pub(crate) u64);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub(crate) struct ListId(pub(crate) u64);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub(crate) struct CardId(pub(crate) u64);

pub(crate) type CardDropTarget = (ListId, CardId, eframe::egui::Rect);

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Card {
    pub(crate) id: CardId,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) color: PaletteColor,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct List {
    pub(crate) id: ListId,
    pub(crate) title: String,
    pub(crate) color: PaletteColor,
    pub(crate) cards: Vec<Card>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Board {
    pub(crate) id: BoardId,
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) background: Option<Background>,
    #[serde(default)]
    pub(crate) lists: Vec<List>,
}

pub(crate) const STATE_VERSION: u32 = 3;
pub(crate) const ARCHIVE_VERSION: u32 = 3;

#[derive(Serialize, Deserialize)]
pub(crate) struct PersistedState {
    pub(crate) version: u32,
    pub(crate) next_id: u64,
    #[serde(default)]
    pub(crate) current_board_id: Option<BoardId>,
    #[serde(default)]
    pub(crate) boards: Vec<Board>,
    // Legacy single-board fields (state versions 1 and 2).
    #[serde(
        default = "default_workspace_title",
        skip_serializing_if = "String::is_empty"
    )]
    pub(crate) title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) background: Option<Background>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) lists: Vec<List>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ArchivedCard {
    pub(crate) id: CardId,
    #[serde(default)]
    pub(crate) board_id: Option<BoardId>,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) color: PaletteColor,
    pub(crate) list_id: ListId,
    pub(crate) list_title: String,
    pub(crate) list_color: PaletteColor,
    #[serde(default)]
    pub(crate) archived_at: u64,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct ArchiveState {
    pub(crate) version: u32,
    pub(crate) cards: Vec<ArchivedCard>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) struct Focus {
    pub(crate) list: Option<ListId>,
    pub(crate) card: Option<CardId>,
}

#[derive(Clone)]
pub(crate) enum InlineEdit {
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
    NewList {
        text: String,
        focus: bool,
    },
}

pub(crate) enum Dialog {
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
    pub(crate) fn markdown_editor_mut(&mut self) -> Option<&mut MarkdownEditorState> {
        match self {
            Dialog::NewCard { editor, .. } | Dialog::EditCard { editor, .. } => Some(editor),
            _ => None,
        }
    }
}

#[derive(PartialEq, Eq)]
pub(crate) enum DialogResult {
    Keep,
    Save,
    Cancel,
    Archive,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DataDialogMode {
    Export,
    Import,
}

#[derive(Clone, Debug)]
pub(crate) struct DataDialog {
    pub(crate) mode: DataDialogMode,
    pub(crate) path: String,
    pub(crate) message: Option<String>,
    pub(crate) error: bool,
}

impl DataDialog {
    pub(crate) fn new(mode: DataDialogMode) -> Self {
        let path = match mode {
            DataDialogMode::Export => crate::data::default_export_path_display(),
            DataDialogMode::Import => String::new(),
        };
        Self {
            mode,
            path,
            message: None,
            error: false,
        }
    }

    pub(crate) fn set_success(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
        self.error = false;
    }

    pub(crate) fn set_error(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
        self.error = true;
    }
}

pub(crate) enum UiAction {
    SetFocus {
        list: ListId,
        card: Option<CardId>,
    },
    StartNewBoard,
    CreateBoard {
        title: String,
    },
    SelectBoard(BoardId),
    RequestDeleteBoard(BoardId),
    DeleteBoard(BoardId),
    OpenNewList,
    OpenNewListInline,
    CreateListInline {
        title: String,
    },
    OpenEditList(ListId),
    OpenEditListTitle(ListId),
    OpenNewCard(ListId),
    OpenNewCardInline(ListId),
    CreateCardInline {
        list: ListId,
        title: String,
    },
    OpenEditCard(CardId),
    OpenEditCardTitle(CardId),
    DeleteList(ListId),
    DeleteCard(CardId),
    ArchiveCard(CardId),
    OpenArchive,
    CloseArchive,
    RestoreArchivedCard(CardId),
    DeleteArchivedCard(CardId),
    SetCardColor {
        card: CardId,
        color: PaletteColor,
    },
    MoveCardToList {
        card: CardId,
        to_list: ListId,
    },
    MoveCardBefore {
        card: CardId,
        to_list: ListId,
        before: Option<CardId>,
    },
    CommitInlineListTitle {
        list: ListId,
        text: String,
    },
    CommitInlineCardTitle {
        card: CardId,
        text: String,
    },
    OpenHelp,
    OpenBackground,
    OpenExport,
    OpenImport,
    OpenEasterEgg,
}

#[derive(Clone, Copy)]
pub(crate) struct CardDrag {
    pub(crate) card: CardId,
}

pub(crate) fn normalize_title(input: &str, fallback: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed.to_owned()
    }
}
