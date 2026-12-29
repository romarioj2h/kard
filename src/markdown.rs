//! Markdown card descriptions: source editor, rendered preview, and image paste support.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use eframe::egui::{
    self, Color32, ColorImage, Context, CursorIcon, Event, FontFamily, FontId, Frame, Id, Image,
    Key, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, TextureHandle,
    TextureOptions, Ui, Vec2,
    load::SizedTexture,
    pos2,
    text::{CCursor, CCursorRange, Galley, LayoutJob, TextFormat},
};
use image::ImageEncoder as _;

use crate::theme::*;

const LINK_COLOR: Color32 = Color32::from_rgb(0x2D, 0x6A, 0xA8);
pub const DESCRIPTION_EDITOR_ID: &str = "card_description_markdown";

#[derive(Clone)]
enum CachedImage {
    Ready(TextureHandle),
    Error(String),
}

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

// ---------------------------------------------------------------------------
// Paste and clipboard handling
// ---------------------------------------------------------------------------

/// Handles markdown image paste and image file drops before egui processes raw input.
pub fn handle_paste_input(
    ctx: &Context,
    raw_input: &mut egui::RawInput,
    state: &mut MarkdownEditorState,
) {
    if !raw_input.dropped_files.is_empty() {
        let files = std::mem::take(&mut raw_input.dropped_files);
        for file in files {
            let Some(path) = file.path.as_ref() else {
                continue;
            };
            if !is_supported_image_path(path) {
                continue;
            }
            let source = path.to_string_lossy().into_owned();
            let alt = path
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Dropped image".to_owned());
            queue_image(state, &alt, &source);
        }
    }

    let editor_id = Id::new(DESCRIPTION_EDITOR_ID);
    if !ctx.memory(|memory| memory.has_focus(editor_id)) {
        return;
    }

    let has_paste_event = raw_input
        .events
        .iter()
        .any(|event| matches!(event, Event::Paste(_)));
    let has_paste_release = raw_input.events.iter().any(|event| {
        matches!(
            event,
            Event::Key {
                key,
                pressed: false,
                modifiers,
                ..
            } if matches!(*key, Key::V | Key::Paste) && modifiers.command
        )
    });
    if !has_paste_event && !has_paste_release {
        return;
    }

    let mut clipboard_query: Option<Option<String>> = None;
    let mut get_clipboard_source = || -> Option<String> {
        if clipboard_query.is_none() {
            clipboard_query = Some(clipboard_image_source().ok().flatten());
        }
        clipboard_query.clone().flatten()
    };

    if has_paste_event {
        let mut inserted = false;
        let mut paste_event_seen = false;
        raw_input.events.retain(|event| {
            let Event::Paste(text) = event else {
                return true;
            };
            paste_event_seen = true;
            let source = image_source_from_text(text).or_else(|| get_clipboard_source());
            if let Some(source) = source {
                queue_image(state, "Pasted image", &source);
                inserted = true;
                false
            } else {
                true
            }
        });
        if paste_event_seen {
            let _ = inserted;
            state.paste_consumed = !has_paste_release;
            return;
        }
    }

    if has_paste_release {
        if state.paste_consumed {
            state.paste_consumed = false;
            return;
        }
        if let Some(source) = get_clipboard_source() {
            queue_image(state, "Pasted image", &source);
        }
    }
}

fn queue_image(state: &mut MarkdownEditorState, alt: &str, source: &str) {
    let source = if source.starts_with("data:image/") {
        materialize_data_uri(source).unwrap_or_else(|| source.to_owned())
    } else {
        source.to_owned()
    };
    let snippet = format!("![{}]({})", escape_alt(alt), source);
    if let Some(existing) = state.pending_insert.as_mut() {
        existing.push('\n');
        existing.push_str(&snippet);
    } else {
        state.pending_insert = Some(snippet);
    }
}

fn escape_alt(alt: &str) -> String {
    alt.replace(']', "\\]")
}

fn clipboard_image_source() -> Result<Option<String>, String> {
    let mut clipboard = arboard::Clipboard::new()
        .map_err(|err| format!("Could not access the clipboard: {err}"))?;
    if let Ok(image) = clipboard.get_image() {
        let png = encode_clipboard_image_png(image)?;
        let source = match persist_image_bytes(&png, "png") {
            Ok(path) => path,
            Err(_) => format!("data:image/png;base64,{}", encode_base64(&png)),
        };
        return Ok(Some(source));
    }
    if let Ok(paths) = clipboard.get().file_list() {
        for path in paths {
            if is_supported_image_path(&path) {
                return Ok(Some(path.to_string_lossy().into_owned()));
            }
        }
    }
    if let Ok(text) = clipboard.get_text() {
        if let Some(source) = image_source_from_text(&text) {
            if source.starts_with("data:image/") {
                if let Some(path) = materialize_data_uri(&source) {
                    return Ok(Some(path));
                }
            }
            return Ok(Some(source));
        }
    }
    Ok(None)
}

fn encode_clipboard_image_png(image: arboard::ImageData<'_>) -> Result<Vec<u8>, String> {
    let width = u32::try_from(image.width).map_err(|_| "Clipboard image is too wide".to_owned())?;
    let height =
        u32::try_from(image.height).map_err(|_| "Clipboard image is too tall".to_owned())?;
    if width == 0 || height == 0 {
        return Err("Clipboard image is empty".to_owned());
    }
    let expected = width as usize * height as usize * 4;
    if image.bytes.len() != expected {
        return Err("Clipboard image has unexpected pixel data".to_owned());
    }
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png);
    encoder
        .write_image(
            image.bytes.as_ref(),
            width,
            height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|err| format!("Could not encode clipboard image: {err}"))?;
    Ok(png)
}

fn materialize_data_uri(source: &str) -> Option<String> {
    let rest = source.strip_prefix("data:image/")?;
    let (mime, data) = rest.split_once(";base64,")?;
    let mime = mime.split(';').next().unwrap_or("png").to_ascii_lowercase();
    let extension = match mime.as_str() {
        "jpeg" | "jpg" => "jpg",
        "bmp" => "bmp",
        _ => "png",
    };
    let bytes = decode_base64(data)?;
    persist_image_bytes(&bytes, extension).ok()
}

fn image_cache_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_CACHE_HOME") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir).join("kard").join("images");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".cache")
                .join("kard")
                .join("images");
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("kard").join("images");
        }
    }
    std::env::temp_dir().join("kard").join("images")
}

fn persist_image_bytes(bytes: &[u8], extension: &str) -> Result<String, String> {
    let path = store_image_bytes_in_dir(&image_cache_dir(), bytes, extension)?;
    Ok(shorten_home_path(&path))
}

fn store_image_bytes_in_dir(dir: &Path, bytes: &[u8], extension: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|err| format!("Could not create image cache folder: {err}"))?;
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    let extension = extension.trim_start_matches('.').to_ascii_lowercase();
    let path = dir.join(format!("pasted-{:016x}.{}", hasher.finish(), extension));
    if !path.is_file() {
        fs::write(&path, bytes).map_err(|err| format!("Could not save pasted image: {err}"))?;
    }
    Ok(path)
}

fn shorten_home_path(path: &Path) -> String {
    let path_str = path.to_string_lossy();
    if let Ok(home) = std::env::var("HOME") {
        let home = home.trim_end_matches('/');
        if let Some(rest) = path_str.strip_prefix(home) {
            if rest.starts_with('/') {
                return format!("~{rest}");
            }
        }
    }
    path_str.into_owned()
}

fn image_source_from_text(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.contains('\n') || trimmed.contains('\r') {
        return None;
    }
    if trimmed.starts_with("data:image/") && trimmed.contains(";base64,") {
        return Some(trimmed.to_owned());
    }
    let local = resolve_local_image_path(trimmed);
    let path = Path::new(&local);
    if path.is_file() && is_supported_image_path(path) {
        return Some(trimmed.to_owned());
    }
    None
}

fn is_supported_image_path(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "bmp")
    )
}

fn resolve_local_image_path(src: &str) -> String {
    let src = src.trim();
    if let Some(rest) = src.strip_prefix("file://") {
        return decode_percent(rest);
    }
    if let Some(rest) = src.strip_prefix("~/") {
        return format!("{}/{}", std::env::var("HOME").unwrap_or_default(), rest);
    }
    src.to_owned()
}

fn decode_percent(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                out.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        output.push(TABLE[((n >> 18) & 63) as usize] as char);
        output.push(TABLE[((n >> 12) & 63) as usize] as char);
        output.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    output
}

// ---------------------------------------------------------------------------
// Markdown rendering
// ---------------------------------------------------------------------------

fn render_markdown(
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

fn render_markdown_job(ui: &mut Ui, job: LayoutJob, links: &[PreviewLink]) {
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

fn render_markdown_image(ui: &mut Ui, image: &MarkdownImage, state: &mut MarkdownEditorState) {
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

fn extract_markdown_images(text: &str) -> Vec<MarkdownImage> {
    let mut images = Vec::new();
    let mut in_code = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let mut index = 0usize;
        while index < chars.len() {
            if chars[index] == '!' && chars.get(index + 1) == Some(&'[') {
                if let Some((alt, source, next)) = parse_bracket_link(&chars, index + 1) {
                    if !source.trim().is_empty() {
                        images.push(MarkdownImage { alt, source });
                    }
                    index = next;
                    continue;
                }
            }
            index += 1;
        }
    }
    images
}

fn parse_bracket_link(chars: &[char], open_index: usize) -> Option<(String, String, usize)> {
    if chars.get(open_index) != Some(&'[') {
        return None;
    }
    let mut index = open_index + 1;
    let mut label = String::new();
    while index < chars.len() && chars[index] != ']' {
        if chars[index] == '\\' && index + 1 < chars.len() {
            index += 1;
            label.push(chars[index]);
        } else {
            label.push(chars[index]);
        }
        index += 1;
    }
    if index >= chars.len() {
        return None;
    }
    index += 1;
    if chars.get(index) != Some(&'(') {
        return None;
    }
    index += 1;
    let mut url = String::new();
    let mut depth = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == ')' && depth == 0 {
            return Some((label, url.trim().to_owned(), index + 1));
        }
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth = depth.saturating_sub(1);
        }
        url.push(ch);
        index += 1;
    }
    None
}

fn split_numbered(s: &str) -> Option<(&str, &str)> {
    let digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && s[digits..].starts_with(". ") {
        Some((&s[..digits + 1], &s[digits + 2..]))
    } else {
        None
    }
}

fn append_inline(
    job: &mut LayoutJob,
    text: &str,
    size: f32,
    color: Color32,
    bold_init: bool,
    italic_init: bool,
    char_offset: &mut usize,
    links: &mut Vec<PreviewLink>,
) {
    let mut bold = bold_init;
    let mut italic = italic_init;
    let mut code = false;
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0usize;

    while index < chars.len() {
        let ch = chars[index];

        if ch == '!' && chars.get(index + 1) == Some(&'[') {
            if let Some((_alt, _source, next)) = parse_bracket_link(&chars, index + 1) {
                flush_inline(job, &mut buf, char_offset, size, color, bold, italic, code);
                index = next;
                continue;
            }
        }

        if ch == '[' {
            if let Some((label, url, next)) = parse_bracket_link(&chars, index) {
                flush_inline(job, &mut buf, char_offset, size, color, bold, italic, code);
                if url.trim().is_empty() {
                    let fmt = inline_format(size, color, bold, italic, code, false);
                    job.append(&label, 0.0, fmt);
                    *char_offset += label.chars().count();
                } else {
                    let fmt = inline_format(size, color, bold, italic, code, true);
                    let start = *char_offset;
                    job.append(&label, 0.0, fmt);
                    *char_offset += label.chars().count();
                    let end = *char_offset;
                    if end > start {
                        links.push(PreviewLink {
                            start,
                            end,
                            url: normalize_markdown_url(&url),
                        });
                    }
                }
                index = next;
                continue;
            }
        }

        match ch {
            '`' => {
                flush_inline(job, &mut buf, char_offset, size, color, bold, italic, code);
                code = !code;
                index += 1;
            }
            '*' => {
                if chars.get(index + 1) == Some(&'*') {
                    flush_inline(job, &mut buf, char_offset, size, color, bold, italic, code);
                    bold = !bold;
                    index += 2;
                } else {
                    flush_inline(job, &mut buf, char_offset, size, color, bold, italic, code);
                    italic = !italic;
                    index += 1;
                }
            }
            _ => {
                buf.push(ch);
                index += 1;
            }
        }
    }
    flush_inline(job, &mut buf, char_offset, size, color, bold, italic, code);
}

#[allow(clippy::too_many_arguments)]
fn flush_inline(
    job: &mut LayoutJob,
    buf: &mut String,
    char_offset: &mut usize,
    size: f32,
    color: Color32,
    bold: bool,
    italic: bool,
    code: bool,
) {
    if buf.is_empty() {
        return;
    }
    let fmt = inline_format(size, color, bold, italic, code, false);
    job.append(buf, 0.0, fmt);
    *char_offset += buf.chars().count();
    buf.clear();
}

fn inline_format(
    size: f32,
    color: Color32,
    bold: bool,
    italic: bool,
    code: bool,
    is_link: bool,
) -> TextFormat {
    let font = if code {
        FontId::new((size - 0.5).max(8.0), FontFamily::Monospace)
    } else if bold {
        semibold(size)
    } else {
        regular(size)
    };
    TextFormat {
        font_id: font,
        color: if is_link {
            LINK_COLOR
        } else if code {
            WARNING_TEXT
        } else if bold {
            INK
        } else {
            color
        },
        background: if code {
            FIELD_SOFT
        } else {
            Color32::TRANSPARENT
        },
        underline: if is_link {
            Stroke::new(1.2, LINK_COLOR)
        } else {
            Stroke::NONE
        },
        italics: italic && !code,
        ..Default::default()
    }
}

fn normalize_markdown_url(raw: &str) -> String {
    let raw = raw.trim();
    if raw.contains("://")
        || raw.starts_with("mailto:")
        || raw.starts_with('/')
        || raw.starts_with('#')
        || raw.starts_with("file:")
    {
        raw.to_owned()
    } else {
        format!("https://{raw}")
    }
}

fn link_url_at_pointer(
    galley: &Galley,
    galley_pos: Pos2,
    links: &[PreviewLink],
    pointer: Pos2,
) -> Option<String> {
    let mut char_index = 0usize;
    for placed in &galley.rows {
        let row_rect = Rect::from_min_size(
            pos2(galley_pos.x + placed.pos.x, galley_pos.y + placed.pos.y),
            placed.row.size,
        );
        if row_rect.contains(pointer) {
            let mut index = char_index;
            for glyph in &placed.row.glyphs {
                let x0 = galley_pos.x + placed.pos.x + glyph.pos.x;
                let x1 = x0 + glyph.advance_width;
                if pointer.x >= x0 && pointer.x <= x1 {
                    if let Some(link) = links
                        .iter()
                        .find(|link| link.start <= index && index < link.end)
                    {
                        return Some(link.url.clone());
                    }
                }
                index += 1;
            }
        }
        char_index += placed.row.glyphs.len();
        if placed.ends_with_newline {
            char_index += 1;
        }
    }
    None
}

fn open_link_url(ctx: &Context, url: &str) {
    let url = url.trim();
    if url.is_empty() || url.starts_with('#') {
        return;
    }
    let target = if url.starts_with('/') {
        format!("file://{url}")
    } else if let Some(rest) = url.strip_prefix("~/") {
        format!(
            "file://{}/{}",
            std::env::var("HOME").unwrap_or_default(),
            rest
        )
    } else {
        url.to_owned()
    };
    ctx.open_url(egui::OpenUrl::new_tab(target));
}

// ---------------------------------------------------------------------------
// Image loading
// ---------------------------------------------------------------------------

fn load_image_cached(
    ctx: &Context,
    source: &str,
    cache: &mut HashMap<String, CachedImage>,
) -> CachedImage {
    if let Some(cached) = cache.get(source) {
        return cached.clone();
    }
    let loaded = load_image_texture(ctx, source);
    cache.insert(source.to_owned(), loaded.clone());
    loaded
}

fn load_image_texture(ctx: &Context, source: &str) -> CachedImage {
    match load_image_bytes(source) {
        Ok(bytes) => match image::load_from_memory(&bytes) {
            Ok(decoded) => {
                let rgba = decoded.to_rgba8();
                let (width, height) = rgba.dimensions();
                let color = ColorImage::from_rgba_unmultiplied(
                    [width as usize, height as usize],
                    rgba.as_raw(),
                );
                let mut hasher = DefaultHasher::new();
                source.hash(&mut hasher);
                let texture = ctx.load_texture(
                    format!("kard-markdown-image-{:016x}", hasher.finish()),
                    color,
                    TextureOptions::LINEAR,
                );
                CachedImage::Ready(texture)
            }
            Err(err) => CachedImage::Error(format!("Could not decode image: {err}")),
        },
        Err(err) => CachedImage::Error(err),
    }
}

fn load_image_bytes(source: &str) -> Result<Vec<u8>, String> {
    let src = source.trim();
    if src.is_empty() {
        return Err("Enter an image path or URL".to_owned());
    }
    if src.starts_with("data:") {
        let Some(index) = src.find(";base64,") else {
            return Err("Unsupported data URI (use base64)".to_owned());
        };
        let data = &src[index + 8..];
        return decode_base64(data).ok_or_else(|| "Invalid base64 image data".to_owned());
    }
    if src.starts_with("http://") || src.starts_with("https://") {
        let output = ProcessCommand::new("curl")
            .args([
                "-L",
                "--fail",
                "--silent",
                "--show-error",
                "--max-time",
                "8",
                src,
            ])
            .output()
            .map_err(|err| format!("Could not run curl to download the image: {err}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Could not download image: {}", stderr.trim()));
        }
        return Ok(output.stdout);
    }
    let path = resolve_local_image_path(src);
    fs::read(&path).map_err(|err| format!("Could not read image: {err}"))
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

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
