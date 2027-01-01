use eframe::App;
use eframe::egui::{self, CentralPanel, Context, Frame, Margin, Panel, Stroke, Ui};

use crate::app::KardApp;
use crate::archive::show_archive_modal;
use crate::background_picker;
use crate::board::render_board;
use crate::board_chrome::{render_header, render_no_board_state};
use crate::boards::{self, DeleteBoardModalOutcome};
use crate::data::{self, DataDialogOutcome};
use crate::dialogs::show_dialog;
use crate::markdown;
use crate::model::*;
use crate::overlays;
use crate::sidebar::render_sidebar;
use crate::storage;
use crate::theme::*;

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

        let interactive_board = self.dialog.is_none()
            && self.inline_edit.is_none()
            && !self.archive_open
            && !self.help_open
            && !self.background_open
            && self.data_dialog.is_none()
            && !self.easter_open
            && self.pending_delete_board.is_none();
        let mut scroll_to_focus = self.scroll_to_focus;
        self.scroll_to_focus = false;
        if interactive_board && !ctx.egui_wants_keyboard_input() && self.handle_keyboard(&ctx) {
            scroll_to_focus = true;
        }

        let mut actions = Vec::new();
        let mut inline_edit = self.inline_edit.take();
        let mut repaint = false;

        let sidebar_width = if self.sidebar_collapsed { 64.0 } else { 256.0 };
        Panel::left("workspace_sidebar")
            .resizable(false)
            .exact_size(sidebar_width)
            .show_separator_line(false)
            .frame(Frame::new().fill(SIDEBAR).inner_margin(Margin {
                left: 8,
                right: 8,
                top: 0,
                bottom: 8,
            }))
            .show(ui, |ui| {
                render_sidebar(
                    ui,
                    &mut self.sidebar_collapsed,
                    &self.boards,
                    self.current_board_id,
                    &mut actions,
                    &mut self.logo_clicks,
                    &mut self.logo_last_click,
                    &mut self.creating_board,
                    &mut self.new_board_focus,
                );
            });

        if let Some(board_idx) = self.current_board_index() {
            let archive_count = self.archived_count_for_current_board();
            Panel::top("workspace_header")
                .resizable(false)
                .show_separator_line(true)
                .frame(Frame::new().fill(CARD).inner_margin(Margin {
                    left: 20,
                    right: 16,
                    top: 10,
                    bottom: 10,
                }))
                .show(ui, |ui| {
                    if render_header(
                        ui,
                        &mut self.boards[board_idx].title,
                        archive_count,
                        &mut actions,
                    ) {
                        self.dirty = true;
                    }
                });
        }

        CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ui, |ui| {
                if let Some(board_idx) = self.current_board_index() {
                    render_board(
                        ui,
                        &self.boards[board_idx].lists,
                        self.boards[board_idx].background.as_ref(),
                        self.focus,
                        &mut actions,
                        &mut inline_edit,
                        scroll_to_focus,
                    );
                } else {
                    let height = ui.available_height().max(180.0);
                    render_no_board_state(ui, &mut actions, height);
                }
            });

        self.inline_edit = inline_edit;
        repaint |= !actions.is_empty();
        self.apply_actions(actions);
        self.normalize_focus();
        if self.scroll_to_focus {
            repaint = true;
        }

        if let Some(mut dialog) = self.dialog.take() {
            let result = show_dialog(&ctx, &mut dialog);
            match result {
                DialogResult::Keep => self.dialog = Some(dialog),
                DialogResult::Save => {
                    repaint = true;
                    self.save_dialog(dialog);
                }
                DialogResult::Cancel => repaint = true,
                DialogResult::Archive => {
                    repaint = true;
                    if let Dialog::EditCard { card, .. } = dialog {
                        self.apply_action(UiAction::ArchiveCard(card));
                    }
                }
            }
        }
        if let Some(board_id) = self.pending_delete_board {
            if let Some(title) = self
                .boards
                .iter()
                .find(|board| board.id == board_id)
                .map(|board| board.title.clone())
            {
                match boards::show_delete_board_modal(&ctx, &title) {
                    DeleteBoardModalOutcome::Keep => {}
                    DeleteBoardModalOutcome::Cancel => {
                        self.pending_delete_board = None;
                        repaint = true;
                    }
                    DeleteBoardModalOutcome::Confirm => {
                        self.pending_delete_board = None;
                        self.apply_action(UiAction::DeleteBoard(board_id));
                        repaint = true;
                    }
                }
            } else {
                self.pending_delete_board = None;
                repaint = true;
            }
        }
        if self.archive_open {
            let visible_archive = self.archived_for_current_board();
            if let Some(action) =
                show_archive_modal(&ctx, &visible_archive, &mut self.archive_editor)
            {
                self.apply_action(action);
                repaint = true;
            }
        }
        if self.background_open {
            if let Some(board_idx) = self.current_board_index() {
                let outcome = background_picker::show_background_picker(
                    &ctx,
                    &mut self.boards[board_idx].background,
                    &mut self.background_tab,
                    &mut self.background_custom_color,
                );
                if outcome.changed {
                    self.dirty = true;
                    repaint = true;
                }
                if outcome.close {
                    self.background_open = false;
                    repaint = true;
                }
            } else {
                self.background_open = false;
                repaint = true;
            }
        }
        if self.help_open && overlays::show_help_modal(&ctx) {
            self.help_open = false;
            repaint = true;
        }
        if self.easter_open && overlays::show_easter_egg(&ctx) {
            self.easter_open = false;
            repaint = true;
        }
        if let Some(mut dialog) = self.data_dialog.take() {
            match data::show_data_dialog(&ctx, &mut dialog) {
                DataDialogOutcome::Keep => self.data_dialog = Some(dialog),
                DataDialogOutcome::Close => repaint = true,
                DataDialogOutcome::Run => {
                    repaint = true;
                    let path = storage::expand_user_path(&dialog.path);
                    let result = match dialog.mode {
                        DataDialogMode::Export => self
                            .export_to_path(&path)
                            .map(|()| format!("Exported to {}", path.display())),
                        DataDialogMode::Import => self
                            .import_from_path(&path)
                            .map(|()| "Import successful!".to_owned()),
                    };
                    match result {
                        Ok(message) => dialog.set_success(message),
                        Err(error) => dialog.set_error(error),
                    }
                    self.data_dialog = Some(dialog);
                }
            }
        }
        self.normalize_focus();
        if repaint || self.dirty || self.archive_dirty {
            ctx.request_repaint();
        }
        if self.dirty {
            self.save_persisted();
        }
        if self.archive_dirty {
            self.save_archive_persisted();
        }
    }
}

pub(crate) fn configure_style(ctx: &Context) {
    ctx.all_styles_mut(|style| {
        style.visuals.window_fill = CARD;
        style.visuals.window_stroke = Stroke::new(1.0, BORDER);
        style.visuals.window_shadow = soft_shadow(28);
        style.visuals.popup_shadow = soft_shadow(28);
        style.visuals.window_corner_radius = egui::CornerRadius::same(10);
        style.visuals.menu_corner_radius = egui::CornerRadius::same(8);

        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.weak_bg_fill = FIELD_SOFT;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);

        style.visuals.widgets.hovered.bg_fill = FIELD_SOFT;
        style.visuals.widgets.hovered.weak_bg_fill = FIELD_SOFT;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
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
