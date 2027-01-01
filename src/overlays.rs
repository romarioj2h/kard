use eframe::egui::{
    self, Align, Align2, Context, Frame, Id, Key, Layout, Margin, Modifiers, RichText, Sense,
    Stroke, vec2,
};

use crate::theme::*;
use crate::widgets::pill_button;

const SHORTCUTS: [(&str, &str); 9] = [
    ("Close modal or help overlay", "Esc"),
    ("Show / hide keyboard shortcuts", "Shift + ?"),
    ("Navigate cards and lists", "← ↑ ↓ →"),
    ("Open focused card or list", "Enter"),
    ("Create card in focused list", "Shift + Enter"),
    ("Archive focused card", "Delete"),
    ("Save any dialog", "Ctrl + Enter"),
    ("Previous board", "Ctrl + ↑"),
    ("Next board", "Ctrl + ↓"),
];

pub(crate) fn show_help_modal(ctx: &Context) -> bool {
    let viewport = ctx.content_rect();
    let width = (viewport.width() - 48.0).clamp(300.0, 480.0);
    let modal_id = Id::new("help_modal");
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
            ui.label(
                RichText::new("Keyboard Shortcuts")
                    .font(semibold(18.0))
                    .color(INK),
            );
            ui.add_space(14.0);
            for (index, (description, key)) in SHORTCUTS.iter().enumerate() {
                if index > 0 {
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().line_segment(
                        [
                            egui::pos2(rect.left(), rect.center().y),
                            egui::pos2(rect.right(), rect.center().y),
                        ],
                        Stroke::new(1.0, HAIRLINE),
                    );
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.set_min_height(26.0);
                    ui.label(RichText::new(*description).font(regular(13.5)).color(INK));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let galley =
                            ui.painter()
                                .layout_no_wrap((*key).to_owned(), medium(11.5), INK);
                        let kbd_w = galley.size().x + 16.0;
                        let (rect, _) = ui.allocate_exact_size(vec2(kbd_w, 24.0), Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 5.0, FIELD_SOFT);
                        painter.galley(
                            egui::pos2(
                                rect.center().x - galley.size().x * 0.5,
                                rect.center().y - galley.size().y * 0.5,
                            ),
                            galley,
                            INK,
                        );
                    });
                });
                ui.add_space(8.0);
            }
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (close_rect, _) = ui.allocate_exact_size(vec2(96.0, 36.0), Sense::hover());
                if pill_button(ui, Id::new("help_close"), close_rect, "Close", true, true) {
                    close = true;
                }
            });
        });
    if modal.should_close() {
        close = true;
    }
    if ctx.input_mut(|i| {
        i.consume_key(Modifiers::SHIFT, Key::Questionmark)
            || i.consume_key(Modifiers::NONE, Key::Questionmark)
            || i.consume_key(Modifiers::SHIFT, Key::Slash)
    }) {
        close = true;
    }
    close
}

pub(crate) fn show_easter_egg(ctx: &Context) -> bool {
    let viewport = ctx.content_rect();
    let width = (viewport.width() - 48.0).clamp(280.0, 420.0);
    let modal_id = Id::new("goat_easter_egg");
    let mut close = false;
    let modal = egui::Modal::new(modal_id)
        .frame(
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(12)
                .inner_margin(Margin::same(24))
                .shadow(soft_shadow(40)),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Goat Surprise!").font(bold(20.0)).color(INK));
                ui.add_space(10.0);
                let (icon_rect, _) = ui.allocate_exact_size(vec2(width, 100.0), Sense::hover());
                ui.painter().text(
                    icon_rect.center(),
                    Align2::CENTER_CENTER,
                    "GOAT",
                    bold(54.0),
                    ACCENT,
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "You found the goat easter egg!\nClick the logo 5 times to see it again.",
                    )
                    .font(regular(13.0))
                    .color(MUTED),
                );
                ui.add_space(16.0);
                let (close_rect, _) = ui.allocate_exact_size(vec2(110.0, 36.0), Sense::hover());
                if pill_button(
                    ui,
                    Id::new("easter_close_visual"),
                    close_rect,
                    "Close",
                    true,
                    true,
                ) {
                    close = true;
                }
            });
        });
    if modal.should_close() {
        close = true;
    }
    if let Some(action) = ui_close_shortcut(ctx) {
        let _ = action;
        close = true;
    }
    close
}

fn ui_close_shortcut(ctx: &Context) -> Option<()> {
    if ctx.input_mut(|i| {
        i.consume_key(Modifiers::NONE, Key::Escape)
            || i.consume_key(Modifiers::SHIFT, Key::Questionmark)
    }) {
        Some(())
    } else {
        None
    }
}
