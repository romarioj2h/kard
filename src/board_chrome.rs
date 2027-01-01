use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Stroke, TextEdit, Ui, Vec2,
    pos2, text::LayoutJob, text::TextFormat, vec2,
};

use crate::model::*;
use crate::theme::*;
use crate::widgets::{IconKind, coral_button, toolbar_button};

pub(crate) fn render_header(
    ui: &mut Ui,
    title: &mut String,
    archive_count: usize,
    actions: &mut Vec<UiAction>,
) -> bool {
    let mut changed = false;
    let width = ui.available_width();
    let title_width = (width - 360.0).clamp(120.0, 420.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let response = ui.add(
            TextEdit::singleline(title)
                .frame(egui::Frame::NONE)
                .hint_text("Untitled board")
                .font(bold(18.0))
                .text_color(INK)
                .desired_width(title_width)
                .margin(egui::Margin::symmetric(2, 6)),
        );
        if response.changed() {
            changed = true;
        }
        if response.lost_focus() && title.trim().is_empty() {
            *title = default_board_title();
            changed = true;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if toolbar_button(
                ui,
                ui.make_persistent_id("toolbar_shortcuts"),
                "Shortcuts",
                Some(IconKind::Keyboard),
            ) {
                actions.push(UiAction::OpenHelp);
            }
            if toolbar_button(
                ui,
                ui.make_persistent_id("toolbar_background"),
                "Background",
                Some(IconKind::Palette),
            ) {
                actions.push(UiAction::OpenBackground);
            }
            let archive_label = if archive_count > 0 {
                format!("Archive ({archive_count})")
            } else {
                "Archive".to_owned()
            };
            if toolbar_button(
                ui,
                ui.make_persistent_id("toolbar_archive"),
                &archive_label,
                Some(IconKind::Archive),
            ) {
                actions.push(UiAction::OpenArchive);
            }
        });
    });
    changed
}

pub(crate) fn render_no_board_state(ui: &mut Ui, actions: &mut Vec<UiAction>, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let cx = rect.center().x;
    let block_h = 270.0;
    let top = rect.top() + ((height - block_h) * 0.5).max(0.0) - 6.0;
    {
        let painter = ui.painter_at(rect);
        paint_board_illustration(&painter, pos2(cx, top + 68.0));
        painter.text(
            pos2(cx, top + 160.0),
            Align2::CENTER_CENTER,
            "No board selected",
            semibold(20.0),
            INK,
        );
        painter.text(
            pos2(cx, top + 188.0),
            Align2::CENTER_CENTER,
            "Create a board in the sidebar to get started.",
            regular(13.5),
            MUTED,
        );
    }
    let cta_rect = Rect::from_center_size(pos2(cx, top + 236.0), vec2(190.0, 40.0));
    if coral_button(
        ui,
        ui.make_persistent_id("no_board_new_board"),
        cta_rect,
        "Create new board",
        true,
    ) {
        actions.push(UiAction::StartNewBoard);
    }
}

pub(crate) fn render_empty_state(ui: &mut Ui, actions: &mut Vec<UiAction>, height: f32) {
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
            "No lists yet",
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

pub(crate) fn paint_board_illustration(painter: &egui::Painter, center: Pos2) {
    painter.circle_filled(center, 64.0, Color32::from_rgb(0xDB, 0xEA, 0xFE));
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
            egui::StrokeKind::Inside,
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
                BORDER,
            );
            y += 12.0;
        }
    }
}

pub(crate) fn paint_tracked(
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
