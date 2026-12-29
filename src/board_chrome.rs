use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2,
    text::LayoutJob, text::TextFormat, vec2,
};

use crate::model::*;
use crate::theme::*;
use crate::widgets::coral_button;

pub(crate) fn render_board_header(ui: &mut Ui, width: f32, lists: &[List]) {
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

pub(crate) fn render_footer(ui: &mut Ui, lists: &[List], width: f32) {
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

pub(crate) fn paint_board_logo(painter: &egui::Painter, center: Pos2, size: f32) {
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

pub(crate) fn paint_board_illustration(painter: &egui::Painter, center: Pos2) {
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
