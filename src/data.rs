use std::collections::HashSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::{
    self, Align, Context, Frame, Id, Key, Layout, Margin, Modifiers, RichText, Sense, Stroke,
    TextEdit, vec2,
};
use serde::{Deserialize, Serialize};

use crate::app::KardApp;
use crate::model::*;
use crate::storage;
use crate::theme::*;
use crate::widgets::pill_button;

pub(crate) const EXPORT_VERSION: u32 = 2;

#[derive(Serialize, Deserialize)]
pub(crate) struct ExportBundle {
    pub(crate) version: u32,
    #[serde(default)]
    pub(crate) exported_at: String,
    pub(crate) data: ExportData,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct ExportData {
    #[serde(default)]
    pub(crate) boards: Vec<Board>,
    #[serde(default)]
    pub(crate) current_board_id: Option<BoardId>,
    // Legacy single-board export fields (export version 1).
    #[serde(default = "default_workspace_title")]
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) background: Option<Background>,
    #[serde(default = "default_next_id")]
    pub(crate) next_id: u64,
    #[serde(default)]
    pub(crate) lists: Vec<List>,
    #[serde(default)]
    pub(crate) archived_cards: Vec<ArchivedCard>,
}

fn default_next_id() -> u64 {
    1
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

fn date_parts(unix: u64) -> (i64, u32, u32, u64, u64, u64) {
    let days = (unix / 86_400) as i64;
    let rem = unix % 86_400;
    let (year, month, day) = civil_from_days(days);
    (year, month, day, rem / 3600, (rem % 3600) / 60, rem % 60)
}

pub(crate) fn today_date_string() -> String {
    let (year, month, day, _, _, _) = date_parts(unix_now());
    format!("{year:04}-{month:02}-{day:02}")
}

fn iso_timestamp() -> String {
    let (year, month, day, hour, minute, second) = date_parts(unix_now());
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub(crate) fn format_unix_date(unix: u64) -> String {
    if unix == 0 {
        return String::new();
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (year, month, day, _, _, _) = date_parts(unix);
    let month_name = MONTHS
        .get(month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("");
    format!("{month_name} {day}, {year}")
}

pub(crate) fn default_export_path_display() -> String {
    format!("~/kard-backup-{}.json", today_date_string())
}

impl KardApp {
    pub(crate) fn export_bundle(&self) -> ExportBundle {
        ExportBundle {
            version: EXPORT_VERSION,
            exported_at: iso_timestamp(),
            data: ExportData {
                boards: self.boards.clone(),
                current_board_id: self.current_board_id,
                title: String::new(),
                background: None,
                next_id: self.next_id,
                lists: Vec::new(),
                archived_cards: self.archive.clone(),
            },
        }
    }

    pub(crate) fn export_to_path(&self, path: &Path) -> Result<(), String> {
        if path.as_os_str().is_empty() {
            return Err("Please enter a file path".to_owned());
        }
        let bundle = self.export_bundle();
        let json = serde_json::to_string_pretty(&bundle)
            .map_err(|err| format!("Could not serialize backup: {err}"))?;
        storage::atomic_write(path, json.as_bytes())
    }

    pub(crate) fn import_from_path(&mut self, path: &Path) -> Result<(), String> {
        if path.as_os_str().is_empty() {
            return Err("Please enter a file path".to_owned());
        }
        let raw = std::fs::read_to_string(path)
            .map_err(|err| format!("Could not read backup file: {err}"))?;
        let bundle: ExportBundle =
            serde_json::from_str(&raw).map_err(|err| format!("Invalid backup file: {err}"))?;
        self.import_bundle(bundle)
    }

    pub(crate) fn import_bundle(&mut self, bundle: ExportBundle) -> Result<(), String> {
        if bundle.version != 1 && bundle.version != EXPORT_VERSION {
            return Err(format!("Unsupported export version: {}", bundle.version));
        }
        let legacy_export = bundle.version == 1;
        let data = bundle.data;
        let persisted = PersistedState {
            version: if legacy_export { 2 } else { STATE_VERSION },
            next_id: data.next_id.max(1),
            current_board_id: if legacy_export {
                None
            } else {
                data.current_board_id
            },
            boards: if legacy_export {
                Vec::new()
            } else {
                data.boards
            },
            title: if legacy_export {
                data.title
            } else {
                String::new()
            },
            background: if legacy_export { data.background } else { None },
            lists: if legacy_export {
                data.lists
            } else {
                Vec::new()
            },
        };
        let imported = Self::from_persisted(persisted);
        let mut next_id = imported.next_id;
        let mut seen: HashSet<u64> = HashSet::new();
        for board in &imported.boards {
            seen.insert(board.id.0);
            for list in &board.lists {
                seen.insert(list.id.0);
                for card in &list.cards {
                    seen.insert(card.id.0);
                }
            }
        }
        let fallback_board = imported
            .current_board_id
            .or_else(|| imported.boards.first().map(|board| board.id));
        let mut archived = data.archived_cards;
        for card in &mut archived {
            let valid_board = card
                .board_id
                .filter(|id| imported.boards.iter().any(|board| board.id == *id));
            if valid_board.is_none() {
                card.board_id = fallback_board;
            }
            if card.id.0 == 0 || !seen.insert(card.id.0) {
                card.id = CardId(next_id);
                next_id = next_id.saturating_add(1);
                seen.insert(card.id.0);
            }
            next_id = next_id.max(card.id.0.saturating_add(1));
        }
        self.boards = imported.boards.clone();
        self.current_board_id = imported.current_board_id;
        self.next_id = next_id;
        self.focus = imported.focus;
        self.archive = archived;
        self.inline_edit = None;
        self.dialog = None;
        self.archive_open = false;
        self.help_open = false;
        self.background_open = false;
        self.easter_open = false;
        self.scroll_to_focus = false;
        self.creating_board = None;
        self.new_board_focus = false;
        self.pending_delete_board = None;
        self.normalize_focus();
        self.dirty = true;
        self.archive_dirty = true;
        Ok(())
    }
}

pub(crate) enum DataDialogOutcome {
    Keep,
    Close,
    Run,
}

pub(crate) fn show_data_dialog(ctx: &Context, dialog: &mut DataDialog) -> DataDialogOutcome {
    let viewport = ctx.content_rect();
    let width = (viewport.width() - 48.0).clamp(320.0, 540.0);
    let (heading, action_label, hint, description) = match dialog.mode {
        DataDialogMode::Export => (
            "Export data",
            "Export",
            "~/kard-backup.json",
            "Save a JSON backup of your boards, lists, cards, archive and settings.",
        ),
        DataDialogMode::Import => (
            "Import data",
            "Import",
            "~/kard-backup.json",
            "Load a Kard backup file and replace your current boards and archive.",
        ),
    };
    let modal_id = Id::new("data_dialog");
    let mut run = false;
    let mut close = false;
    let modal = egui::Modal::new(modal_id)
        .frame(
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(12)
                .inner_margin(Margin::same(24))
                .shadow(soft_shadow(36)),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(heading).font(semibold(18.0)).color(INK));
            ui.add_space(6.0);
            ui.label(RichText::new(description).font(regular(12.5)).color(MUTED));
            ui.add_space(14.0);
            ui.label(
                RichText::new("File path")
                    .font(medium(12.5))
                    .color(mix(INK, MUTED, 0.25)),
            );
            ui.add_space(4.0);
            let field = Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER_STRONG))
                .corner_radius(8)
                .inner_margin(Margin::symmetric(10, 8));
            let field_response = field.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    TextEdit::singleline(&mut dialog.path)
                        .frame(Frame::NONE)
                        .hint_text(hint)
                        .font(regular(13.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::ZERO),
                )
            });
            if field_response.inner.changed() {
                dialog.message = None;
            }
            if field_response.inner.has_focus() {
                let rect = field_response.response.rect;
                ui.painter().rect_stroke(
                    rect,
                    8.0,
                    Stroke::new(1.5, ACCENT),
                    egui::StrokeKind::Inside,
                );
            }
            if let Some(message) = &dialog.message {
                ui.add_space(10.0);
                let color = if dialog.error { DANGER } else { SUCCESS };
                ui.label(RichText::new(message).font(regular(12.5)).color(color));
            }
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (run_rect, _) = ui.allocate_exact_size(vec2(96.0, 36.0), Sense::hover());
                    let enabled = !dialog.path.trim().is_empty();
                    if pill_button(
                        ui,
                        Id::new("data_run"),
                        run_rect,
                        action_label,
                        true,
                        enabled,
                    ) {
                        run = true;
                    }
                    ui.add_space(6.0);
                    let (close_rect, _) = ui.allocate_exact_size(vec2(84.0, 36.0), Sense::hover());
                    if pill_button(ui, Id::new("data_close"), close_rect, "Close", false, true) {
                        close = true;
                    }
                });
            });
        });
    if modal.should_close() {
        close = true;
    }
    if !run
        && !close
        && ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Enter)
                || i.consume_key(Modifiers::COMMAND, Key::Enter)
        })
    {
        run = !dialog.path.trim().is_empty();
    }
    if close {
        DataDialogOutcome::Close
    } else if run {
        DataDialogOutcome::Run
    } else {
        DataDialogOutcome::Keep
    }
}
