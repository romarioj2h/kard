use eframe::egui::{
    self, Color32, CursorIcon, FontFamily, FontId, Frame, Image, Margin, RichText, Sense, Stroke,
    Ui, Vec2,
    load::SizedTexture,
    text::{LayoutJob, TextFormat},
};

use super::image::{CachedImage, load_image_cached};
use super::parser::{
    append_inline, extract_markdown_images, link_url_at_pointer, open_link_url, split_numbered,
};
use super::{MarkdownEditorState, MarkdownImage, PreviewLink};
use crate::theme::*;

pub(super) fn render_markdown(
    ui: &mut Ui,
    text: &str,
    base_size: f32,
    base_color: Color32,
    state: &mut MarkdownEditorState,
) {
    let images = extract_markdown_images(text);
    let mut in_code = false;

    for raw_line in text.lines() {
        let line = raw_line.trim_end();
        let trimmed = line.trim_start();

        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }

        if in_code {
            let mut job = LayoutJob::default();
            job.wrap.max_width = ui.available_width();
            job.append(
                line,
                0.0,
                TextFormat {
                    font_id: FontId::new((base_size - 0.5).max(8.0), FontFamily::Monospace),
                    color: WARNING_TEXT,
                    background: FIELD_SOFT,
                    ..Default::default()
                },
            );
            render_markdown_job(ui, job, &[]);
            continue;
        }

        if trimmed.is_empty() {
            ui.add_space(3.0);
            continue;
        }

        if matches!(trimmed, "---" | "***" | "___") {
            ui.add_space(2.0);
            ui.separator();
            ui.add_space(2.0);
            continue;
        }

        let hash_count = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hash_count) && trimmed.as_bytes().get(hash_count) == Some(&b' ') {
            let content = trimmed[hash_count + 1..].trim_start();
            let size = match hash_count {
                1 => base_size + 5.0,
                2 => base_size + 3.0,
                3 => base_size + 1.5,
                _ => base_size + 0.5,
            };
            let mut job = LayoutJob::default();
            job.wrap.max_width = ui.available_width();
            let mut links = Vec::new();
            let mut char_offset = 0usize;
            append_inline(
                &mut job,
                content,
                size,
                INK,
                true,
                false,
                &mut char_offset,
                &mut links,
            );
            render_markdown_job(ui, job, &links);
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("> ") {
            let mut job = LayoutJob::default();
            job.wrap.max_width = ui.available_width();
            let mut links = Vec::new();
            let mut char_offset = 0usize;
            append_inline(
                &mut job,
                rest,
                base_size,
                mix(base_color, MUTED, 0.5),
                false,
                true,
                &mut char_offset,
                &mut links,
            );
            render_markdown_job(ui, job, &links);
            continue;
        }

        let bullet = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "));
        if let Some(rest) = bullet {
            let mut job = LayoutJob::default();
            job.wrap.max_width = ui.available_width();
            let prefix = "  •  ";
            job.append(
                prefix,
                0.0,
                TextFormat {
                    font_id: regular(base_size),
                    color: ACCENT,
                    ..Default::default()
                },
            );
            let mut links = Vec::new();
            let mut char_offset = prefix.chars().count();
            append_inline(
                &mut job,
                rest,
                base_size,
                base_color,
                false,
                false,
                &mut char_offset,
                &mut links,
            );
            render_markdown_job(ui, job, &links);
            continue;
        }

        if let Some((prefix, rest)) = split_numbered(trimmed) {
            let mut job = LayoutJob::default();
            job.wrap.max_width = ui.available_width();
            let prefix = format!("  {prefix}  ");
            job.append(
                &prefix,
                0.0,
                TextFormat {
                    font_id: regular(base_size),
                    color: base_color,
                    ..Default::default()
                },
            );
            let mut links = Vec::new();
            let mut char_offset = prefix.chars().count();
            append_inline(
                &mut job,
                rest,
                base_size,
                base_color,
                false,
                false,
                &mut char_offset,
                &mut links,
            );
            render_markdown_job(ui, job, &links);
            continue;
        }

        let mut job = LayoutJob::default();
        job.wrap.max_width = ui.available_width();
        let mut links = Vec::new();
        let mut char_offset = 0usize;
        append_inline(
            &mut job,
            line,
            base_size,
            base_color,
            false,
            false,
            &mut char_offset,
            &mut links,
        );
        render_markdown_job(ui, job, &links);
    }

    for image in images {
        render_markdown_image(ui, &image, state);
    }
}

pub(super) fn render_markdown_job(ui: &mut Ui, job: LayoutJob, links: &[PreviewLink]) {
    if job.sections.is_empty() {
        return;
    }
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    if galley.size().y <= 0.0 {
        return;
    }
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), galley.size().y),
        Sense::click(),
    );
    let painter = ui.painter_at(rect);
    painter.galley(rect.min, galley.clone(), INK);

    if !links.is_empty() {
        if let Some(pointer) = ui.ctx().input(|i| i.pointer.hover_pos()) {
            if rect.contains(pointer) {
                if let Some(url) = link_url_at_pointer(&galley, rect.min, links, pointer) {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if response.clicked_by(egui::PointerButton::Primary) {
                        open_link_url(ui.ctx(), &url);
                    }
                }
            }
        }
    }
}

pub(super) fn render_markdown_image(
    ui: &mut Ui,
    image: &MarkdownImage,
    state: &mut MarkdownEditorState,
) {
    let ctx = ui.ctx().clone();
    let loaded = load_image_cached(&ctx, &image.source, &mut state.image_cache);
    Frame::new()
        .fill(Color32::from_rgb(0xFB, 0xF9, 0xF6))
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            match &loaded {
                CachedImage::Ready(texture) => {
                    let max_w = (ui.available_width() - 4.0).max(80.0);
                    ui.add(
                        Image::new(SizedTexture::from_handle(texture))
                            .max_width(max_w)
                            .max_height(220.0)
                            .maintain_aspect_ratio(true)
                            .corner_radius(8),
                    );
                }
                CachedImage::Error(message) => {
                    ui.label(
                        RichText::new(format!("Image unavailable: {message}"))
                            .font(regular(12.0))
                            .color(DANGER),
                    );
                }
            }
            if !image.alt.trim().is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(image.alt.trim())
                        .font(regular(11.0))
                        .color(MUTED),
                );
            }
        });
    ui.add_space(6.0);
}
