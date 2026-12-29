//! Markdown card descriptions: source editor, rendered preview, and image paste support.

mod image;
mod parser;
mod paste;
mod render;

use std::collections::HashMap;

use eframe::egui::{
    self, Color32, Frame, Id, Margin, RichText, Stroke, StrokeKind, TextEdit, Ui,
    text::{CCursor, CCursorRange},
};

use crate::theme::*;

use image::CachedImage;
use render::render_markdown;

pub(crate) use paste::handle_paste_input;

const LINK_COLOR: Color32 = Color32::from_rgb(0x2D, 0x6A, 0xA8);
pub const DESCRIPTION_EDITOR_ID: &str = "card_description_markdown";

#[derive(Default)]
pub struct MarkdownEditorState {
    pending_insert: Option<String>,
    paste_consumed: bool,
    image_cache: HashMap<String, CachedImage>,
}

#[derive(Clone)]
struct PreviewLink {
    start: usize,
    end: usize,
    url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MarkdownImage {
    alt: String,
    source: String,
}

// ---------------------------------------------------------------------------
// Editor UI
// ---------------------------------------------------------------------------

pub fn markdown_editor(ui: &mut Ui, description: &mut String, state: &mut MarkdownEditorState) {
    let frame = Frame::new()
        .fill(Color32::from_rgb(0xFB, 0xF9, 0xF6))
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(12, 8));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        TextEdit::multiline(description)
            .id(Id::new(DESCRIPTION_EDITOR_ID))
            .frame(Frame::NONE)
            .hint_text(
                "Supports # headings, **bold**, *italic*, `code`, - lists, [links](url), ![images](path)",
            )
            .font(regular(14.0))
            .text_color(INK)
            .desired_width(f32::INFINITY)
            .desired_rows(6)
            .margin(Margin::symmetric(0, 2))
            .show(ui)
    });
    let frame_rect = inner.response.rect;
    let output = inner.inner;

    if let Some(pending) = state.pending_insert.take() {
        insert_at_text_edit_cursor(ui, description, &output, &pending);
        ui.ctx().request_repaint();
    }

    if !output.response.has_focus() {
        state.paste_consumed = false;
    }

    if output.response.has_focus() {
        ui.painter().rect_stroke(
            frame_rect.expand(3.0),
            15.0,
            Stroke::new(3.0, alpha(ACCENT, 26)),
            StrokeKind::Outside,
        );
        ui.painter().rect_stroke(
            frame_rect,
            12.0,
            Stroke::new(1.5, ACCENT),
            StrokeKind::Inside,
        );
    }

    ui.add_space(4.0);
    ui.label(
        RichText::new("Markdown  ·  Ctrl+V pastes images")
            .font(regular(11.0))
            .color(FAINT),
    );

    if !description.trim().is_empty() {
        ui.add_space(12.0);
        ui.label(RichText::new("PREVIEW").font(semibold(9.5)).color(MUTED));
        ui.add_space(4.0);
        Frame::new()
            .fill(BG)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(12)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                render_markdown(ui, description, 13.0, mix(INK, MUTED, 0.28), state);
            });
    }
}

fn insert_at_text_edit_cursor(
    ui: &Ui,
    description: &mut String,
    output: &egui::widgets::text_edit::TextEditOutput,
    pending: &str,
) {
    let char_len = description.chars().count();
    let (start, end) = output
        .cursor_range
        .map(|range| {
            let range = range.as_sorted_char_range();
            (range.start.0.min(char_len), range.end.0.min(char_len))
        })
        .unwrap_or((char_len, char_len));
    let chars: Vec<char> = description.chars().collect();
    let mut updated = String::new();
    updated.extend(chars[..start].iter());
    updated.push_str(pending);
    updated.extend(chars[end..].iter());
    *description = updated;

    let cursor = start + pending.chars().count();
    let mut text_state = output.state.clone();
    text_state.cursor.set_char_range(Some(CCursorRange::two(
        CCursor::new(cursor),
        CCursor::new(cursor),
    )));
    text_state.store(ui.ctx(), output.response.id);
    output.response.request_focus();
}

/// Renders a read-only Markdown preview using the standard card preview style.
pub fn markdown_preview(ui: &mut Ui, text: &str, state: &mut MarkdownEditorState) {
    if text.trim().is_empty() {
        return;
    }
    render_markdown(ui, text, 13.0, mix(INK, MUTED, 0.28), state);
}

#[cfg(test)]
mod tests {
    use super::image::decode_base64;
    use super::parser::{append_inline, extract_markdown_images};
    use super::paste::{encode_base64, image_source_from_text, store_image_bytes_in_dir};
    use super::*;
    use eframe::egui::text::LayoutJob;
    use eframe::egui::{Context, Pos2, Rect, Vec2};
    use std::fs;

    #[test]
    fn base64_roundtrip_for_image_data_uri() {
        let bytes = [0u8, 1, 2, 3, 250, 251, 252, 253];
        let encoded = encode_base64(&bytes);
        assert_eq!(decode_base64(&encoded).unwrap(), bytes);
    }

    #[test]
    fn pasted_images_are_stored_as_short_files() {
        let dir = std::env::temp_dir().join(format!(
            "kard-image-store-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let bytes = b"fake png bytes";
        let path = store_image_bytes_in_dir(&dir, bytes, "png").unwrap();
        assert!(path.is_file());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(path.extension().and_then(|ext| ext.to_str()), Some("png"));
        assert!(
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .is_some_and(|stem| stem.starts_with("pasted-"))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn image_sources_are_detected_from_pasted_text() {
        let data = "data:image/png;base64,AAAA";
        assert_eq!(image_source_from_text(data).as_deref(), Some(data));
        assert_eq!(image_source_from_text("just some text"), None);
        assert_eq!(image_source_from_text("https://example.com/a.png"), None);

        let path = std::env::temp_dir().join(format!(
            "kard-markdown-test-{}-{}.png",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&path, b"not really a png").unwrap();
        let path_str = path.to_string_lossy().into_owned();
        assert_eq!(
            image_source_from_text(&path_str).as_deref(),
            Some(path_str.as_str())
        );
        let uri = format!("file://{path_str}");
        assert_eq!(image_source_from_text(&uri).as_deref(), Some(uri.as_str()));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn markdown_images_are_extracted_outside_code_blocks() {
        let text = "Hello\n![Alt text](data:image/png;base64,AAAA)\n```\n![Ignored](path.png)\n```\n![Second](other.png)";
        let images = extract_markdown_images(text);
        assert_eq!(
            images,
            vec![
                MarkdownImage {
                    alt: "Alt text".to_owned(),
                    source: "data:image/png;base64,AAAA".to_owned(),
                },
                MarkdownImage {
                    alt: "Second".to_owned(),
                    source: "other.png".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn markdown_inline_records_clickable_link_ranges() {
        let mut job = LayoutJob::default();
        let mut links = Vec::new();
        let mut offset = 0usize;
        append_inline(
            &mut job,
            "Visit [the site](example.com) and **read** this",
            14.0,
            INK,
            false,
            false,
            &mut offset,
            &mut links,
        );
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "https://example.com");
        assert_eq!(links[0].start, 6);
        assert_eq!(links[0].end, 14);
        assert_eq!(offset, 28);
    }

    #[test]
    fn markdown_editor_renders_preview_without_panicking() {
        let ctx = Context::default();
        crate::theme::install_fonts(&ctx);
        crate::theme::install_style(&ctx);

        let mut description = "# Heading\n\n**Bold** and *italic* with [link](https://example.com)\n- item\n> quote\n\n```\ncode\n```".to_owned();
        let mut state = MarkdownEditorState::default();
        let mut input = egui::RawInput::default();
        input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(640.0, 480.0)));
        let _ = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                markdown_editor(ui, &mut description, &mut state);
            });
        });
    }
}
