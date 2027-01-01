use eframe::egui::{
    self, Align2, Color32, Context, CursorIcon, Frame, Id, Margin, Rect, Sense, Stroke, StrokeKind,
    TextEdit, pos2, vec2,
};

use crate::background::{normalize_hex, paint_background, parse_hex_color};
use crate::model::{Background, GradientStop};
use crate::theme::*;
use crate::widgets::pill_button;

const SOLID_PRESETS: [&str; 18] = [
    "#ef4444", "#f97316", "#f59e0b", "#84cc16", "#22c55e", "#10b981", "#14b8a6", "#06b6d4",
    "#0ea5e9", "#3b82f6", "#6366f1", "#8b5cf6", "#a855f7", "#d946ef", "#ec4899", "#f43f5e",
    "#6b7280", "#1f2937",
];

struct GradientPreset {
    name: &'static str,
    angle: f32,
    stops: &'static [(&'static str, f32)],
}

const GRADIENT_PRESETS: [GradientPreset; 8] = [
    GradientPreset {
        name: "Sunset",
        angle: 135.0,
        stops: &[("#ff6b6b", 0.0), ("#feca57", 100.0)],
    },
    GradientPreset {
        name: "Ocean",
        angle: 135.0,
        stops: &[("#667eea", 0.0), ("#764ba2", 100.0)],
    },
    GradientPreset {
        name: "Forest",
        angle: 135.0,
        stops: &[("#11998e", 0.0), ("#38ef7d", 100.0)],
    },
    GradientPreset {
        name: "Berry",
        angle: 135.0,
        stops: &[("#8e2de2", 0.0), ("#4a00e0", 100.0)],
    },
    GradientPreset {
        name: "Citrus",
        angle: 135.0,
        stops: &[("#f093fb", 0.0), ("#f5576c", 100.0)],
    },
    GradientPreset {
        name: "Sky",
        angle: 135.0,
        stops: &[("#4facfe", 0.0), ("#00f2fe", 100.0)],
    },
    GradientPreset {
        name: "Fire",
        angle: 135.0,
        stops: &[("#f12711", 0.0), ("#f5af19", 100.0)],
    },
    GradientPreset {
        name: "Night",
        angle: 135.0,
        stops: &[("#0f0c29", 0.0), ("#302b63", 50.0), ("#24243e", 100.0)],
    },
];

pub(crate) struct BackgroundPickerOutcome {
    pub(crate) close: bool,
    pub(crate) changed: bool,
}

pub(crate) fn show_background_picker(
    ctx: &Context,
    background: &mut Option<Background>,
    tab: &mut u8,
    custom_color: &mut String,
) -> BackgroundPickerOutcome {
    let modal_id = Id::new("background_picker");
    let area = egui::Modal::default_area(modal_id).anchor(Align2::RIGHT_TOP, vec2(-16.0, 64.0));
    let mut changed = false;
    let mut tab_changed = false;
    let modal = egui::Modal::new(modal_id)
        .area(area)
        .frame(
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(12)
                .inner_margin(Margin::same(0))
                .shadow(soft_shadow(34)),
        )
        .show(ctx, |ui| {
            ui.set_width(384.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (idx, label) in [(0u8, "Solid"), (1u8, "Gradient")] {
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(192.0, 44.0), Sense::click());
                    let response = response.on_hover_cursor(CursorIcon::PointingHand);
                    let active = *tab == idx;
                    let painter = ui.painter_at(rect);
                    if active {
                        painter.rect_filled(rect, 0.0, ACCENT_SOFT);
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            label,
                            medium(13.5),
                            ACCENT,
                        );
                        painter.rect_filled(
                            Rect::from_min_size(
                                pos2(rect.left(), rect.bottom() - 2.0),
                                vec2(rect.width(), 2.0),
                            ),
                            0.0,
                            ACCENT,
                        );
                    } else {
                        let hover = if response.hovered() { FIELD_SOFT } else { CARD };
                        painter.rect_filled(rect, 0.0, hover);
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            label,
                            medium(13.5),
                            MUTED,
                        );
                    }
                    if response.clicked() {
                        *tab = idx;
                        tab_changed = true;
                    }
                }
            });
            let (line_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().line_segment(
                [
                    pos2(line_rect.left(), line_rect.center().y),
                    pos2(line_rect.right(), line_rect.center().y),
                ],
                Stroke::new(1.0, BORDER),
            );
            Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(352.0);
                if *tab == 0 {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for color in SOLID_PRESETS {
                            let selected = matches!(
                                background,
                                Some(Background::Solid { color: current })
                                    if current.eq_ignore_ascii_case(color)
                            );
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
                            let response = response
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text(color);
                            let painter = ui.painter_at(rect);
                            let fill = parse_hex_color(color).unwrap_or(MUTED);
                            painter.rect_filled(rect, 6.0, fill);
                            if selected {
                                painter.rect_stroke(
                                    rect.expand(2.0),
                                    8.0,
                                    Stroke::new(2.0, ACCENT),
                                    StrokeKind::Outside,
                                );
                            } else if response.hovered() {
                                painter.rect_stroke(
                                    rect.expand(1.0),
                                    7.0,
                                    Stroke::new(1.0, alpha(ACCENT, 120)),
                                    StrokeKind::Outside,
                                );
                            }
                            if response.clicked() {
                                *background = Some(Background::Solid {
                                    color: color.to_string(),
                                });
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(14.0);
                    let (line_rect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().line_segment(
                        [
                            pos2(line_rect.left(), line_rect.center().y),
                            pos2(line_rect.right(), line_rect.center().y),
                        ],
                        Stroke::new(1.0, BORDER),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new("Custom Color")
                            .font(medium(12.5))
                            .color(INK),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let preview_color = parse_hex_color(custom_color).unwrap_or(FIELD_SOFT);
                        let (swatch, swatch_resp) =
                            ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                        let painter = ui.painter_at(swatch);
                        painter.rect(
                            swatch,
                            6.0,
                            preview_color,
                            Stroke::new(1.0, BORDER_STRONG),
                            StrokeKind::Inside,
                        );
                        let _ = swatch_resp;
                        let field = Frame::new()
                            .fill(CARD)
                            .stroke(Stroke::new(1.0, BORDER_STRONG))
                            .corner_radius(8)
                            .inner_margin(Margin::symmetric(10, 6));
                        field.show(ui, |ui| {
                            ui.add(
                                TextEdit::singleline(custom_color)
                                    .frame(Frame::NONE)
                                    .font(regular(13.5))
                                    .text_color(INK)
                                    .desired_width(170.0)
                                    .margin(Margin::ZERO),
                            );
                        });
                        if custom_color.chars().count() > 7 {
                            *custom_color = custom_color.chars().take(7).collect();
                        }
                        let normalized = normalize_hex(custom_color);
                        let (apply_rect, _) =
                            ui.allocate_exact_size(vec2(64.0, 32.0), Sense::hover());
                        if pill_button(
                            ui,
                            Id::new("bg_custom_apply"),
                            apply_rect,
                            "Apply",
                            true,
                            normalized.is_some(),
                        ) {
                            if let Some(color) = normalized {
                                *background = Some(Background::Solid { color });
                                changed = true;
                            }
                        }
                    });
                } else {
                    for (index, preset) in GRADIENT_PRESETS.iter().enumerate() {
                        if index > 0 {
                            ui.add_space(8.0);
                        }
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(352.0, 48.0), Sense::click());
                        let response = response.on_hover_cursor(CursorIcon::PointingHand);
                        let painter = ui.painter_at(rect);
                        let stops: Vec<GradientStop> = preset
                            .stops
                            .iter()
                            .map(|(color, position)| GradientStop {
                                color: (*color).to_string(),
                                position: *position,
                            })
                            .collect();
                        let gradient = Background::Gradient {
                            angle: preset.angle,
                            stops: stops.clone(),
                        };
                        paint_background(&painter, rect, &gradient);
                        painter.rect_filled(rect, 6.0, Color32::from_black_alpha(20));
                        let selected = background.as_ref() == Some(&gradient);
                        if selected {
                            painter.rect_stroke(
                                rect.expand(2.0),
                                8.0,
                                Stroke::new(2.0, ACCENT),
                                StrokeKind::Outside,
                            );
                        } else if response.hovered() {
                            painter.rect_stroke(
                                rect.expand(1.0),
                                7.0,
                                Stroke::new(1.0, Color32::from_white_alpha(150)),
                                StrokeKind::Outside,
                            );
                        }
                        let label_pos = rect.center();
                        painter.text(
                            label_pos + vec2(0.0, 1.0),
                            Align2::CENTER_CENTER,
                            preset.name,
                            semibold(13.0),
                            Color32::from_black_alpha(90),
                        );
                        painter.text(
                            label_pos,
                            Align2::CENTER_CENTER,
                            preset.name,
                            semibold(13.0),
                            WHITE,
                        );
                        if response.clicked() {
                            *background = Some(gradient);
                            changed = true;
                        }
                    }
                }
                ui.add_space(16.0);
                let (line_rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().line_segment(
                    [
                        pos2(line_rect.left(), line_rect.center().y),
                        pos2(line_rect.right(), line_rect.center().y),
                    ],
                    Stroke::new(1.0, BORDER),
                );
                ui.add_space(4.0);
                let (remove_rect, remove_resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
                let remove_resp = remove_resp.on_hover_cursor(CursorIcon::PointingHand);
                let painter = ui.painter_at(remove_rect);
                if remove_resp.hovered() {
                    painter.rect_filled(remove_rect, 6.0, FIELD_SOFT);
                }
                let text_color = if remove_resp.hovered() { INK } else { MUTED };
                painter.text(
                    remove_rect.center(),
                    Align2::CENTER_CENTER,
                    "Remove Background",
                    medium(12.5),
                    text_color,
                );
                if remove_resp.clicked() {
                    *background = None;
                    changed = true;
                }
            });
        });
    if changed || tab_changed {
        ctx.request_repaint();
    }
    BackgroundPickerOutcome {
        close: modal.should_close(),
        changed,
    }
}
