use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

use crate::markdown::MarkdownEditorState;
use crate::theme::*;

pub(crate) const LIST_WIDTH: f32 = 320.0;
pub(crate) const FOOTER_HEIGHT: f32 = 38.0;
pub(crate) const CARD_INSET: f32 = 2.0;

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

    pub(crate) fn accent(self) -> Color32 {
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

    pub(crate) fn soft(self) -> Color32 {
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

    pub(crate) fn card_bg(self) -> Color32 {
        self.soft()
    }

    pub(crate) fn border(self) -> Color32 {
        if self == Self::Slate {
            BORDER
        } else {
            mix(self.soft(), self.accent(), 0.30)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub(crate) struct ListId(pub(crate) u64);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub(crate) struct CardId(pub(crate) u64);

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

pub(crate) const STATE_VERSION: u32 = 1;
pub(crate) const ARCHIVE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
pub(crate) struct PersistedState {
    pub(crate) version: u32,
    pub(crate) next_id: u64,
    pub(crate) lists: Vec<List>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ArchivedCard {
    pub(crate) id: CardId,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) color: PaletteColor,
    pub(crate) list_id: ListId,
    pub(crate) list_title: String,
    pub(crate) list_color: PaletteColor,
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
}

pub(crate) enum UiAction {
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
pub(crate) struct CardDrag {
    pub(crate) card: CardId,
    pub(crate) from_list: ListId,
}

pub(crate) fn normalize_title(input: &str, fallback: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed.to_owned()
    }
}
