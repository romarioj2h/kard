use eframe::App;
use eframe::egui::{self, CentralPanel, Context, Frame, Margin, Panel, Stroke, Ui};

use crate::app::KardApp;
use crate::archive::show_archive_modal;
use crate::board::render_main;
use crate::board_chrome::render_footer;
use crate::dialogs::show_dialog;
use crate::markdown;
use crate::model::*;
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

pub(crate) fn configure_style(ctx: &Context) {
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
