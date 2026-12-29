//! A small rich-text description model and inline editor.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::Command as ProcessCommand;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, ColorImage, CursorIcon, Event, FontFamily, FontId, Frame, Id, Image,
    Key, Margin, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, TextureHandle,
    TextureOptions, Ui, Vec2,
    load::SizedTexture,
    pos2,
    text::{CCursor, Galley, LayoutJob, TextFormat},
};
use image::ImageEncoder as _;

use crate::theme::*;

const LINK_COLOR: Color32 = Color32::from_rgb(0x2D, 0x6A, 0xA8);

// ---------------------------------------------------------------------------
// Data model
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InlineAttr {
    Bold,
    Italic,
    Code,
}

impl InlineStyle {
    fn any(self) -> bool {
        self.bold || self.italic || self.code
    }

    fn get(self, attr: InlineAttr) -> bool {
        match attr {
            InlineAttr::Bold => self.bold,
            InlineAttr::Italic => self.italic,
            InlineAttr::Code => self.code,
        }
    }

    fn set(&mut self, attr: InlineAttr, value: bool) {
        match attr {
            InlineAttr::Bold => self.bold = value,
            InlineAttr::Italic => self.italic = value,
            InlineAttr::Code => self.code = value,
        }
    }

    fn merge(self, other: Self) -> Self {
        Self {
            bold: self.bold || other.bold,
            italic: self.italic || other.italic,
            code: self.code || other.code,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleRange {
    pub start: usize,
    pub end: usize,
    pub style: InlineStyle,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BlockKind {
    #[default]
    Paragraph,
    Heading1,
    Heading2,
    Bullet,
    Numbered,
    Quote,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkRange {
    pub start: usize,
    pub end: usize,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichImage {
    pub source: String,
    pub alt: String,
}

#[derive(Clone, Debug, Default)]
pub struct RichDoc {
    pub text: String,
    pub styles: Vec<StyleRange>,
    pub blocks: Vec<BlockKind>,
    pub links: Vec<LinkRange>,
    pub images: Vec<RichImage>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkFocus {
    Text,
    Url,
}

struct LinkDraft {
    start: usize,
    end: usize,
    original_text: String,
    text: String,
    url: String,
    had_selection: bool,
    focus: Option<LinkFocus>,
    error: Option<String>,
}

impl Default for LinkDraft {
    fn default() -> Self {
        Self {
            start: 0,
            end: 0,
            original_text: String::new(),
            text: String::new(),
            url: String::new(),
            had_selection: false,
            focus: Some(LinkFocus::Url),
            error: None,
        }
    }
}

struct ImageDraft {
    source: String,
    alt: String,
    focus: bool,
    error: Option<String>,
}

impl Default for ImageDraft {
    fn default() -> Self {
        Self {
            source: String::new(),
            alt: String::new(),
            focus: true,
            error: None,
        }
    }
}

#[derive(Clone)]
enum CachedImage {
    Ready(TextureHandle),
    Error(String),
}

#[derive(Clone)]
struct DocSnapshot {
    text: String,
    styles: Vec<StyleRange>,
    blocks: Vec<BlockKind>,
    links: Vec<LinkRange>,
    cursor: usize,
    anchor: usize,
}

impl DocSnapshot {
    fn capture(doc: &RichDoc, state: &RichEditorState) -> Self {
        Self {
            text: doc.text.clone(),
            styles: doc.styles.clone(),
            blocks: doc.blocks.clone(),
            links: doc.links.clone(),
            cursor: state.cursor,
            anchor: state.anchor,
        }
    }

    fn restore(self, doc: &mut RichDoc, state: &mut RichEditorState) {
        doc.text = self.text;
        doc.styles = self.styles;
        doc.blocks = self.blocks;
        doc.links = self.links;
        doc.ensure_blocks();
        state.set_selection(self.anchor, self.cursor);
        state.clear_pending();
    }
}

#[derive(Default)]
pub struct RichEditorState {
    cursor: usize,
    anchor: usize,
    desired_x: Option<f32>,
    focus_editor: bool,
    pending_style: Option<InlineStyle>,
    pending_pos: Option<usize>,
    link_draft: Option<LinkDraft>,
    image_draft: Option<ImageDraft>,
    image_cache: HashMap<String, CachedImage>,
    editor_focused: bool,
    paste_consumed: bool,
    dragging: bool,
    undo_stack: Vec<DocSnapshot>,
    redo_stack: Vec<DocSnapshot>,
}

impl RichEditorState {
    fn selection_bounds(&self) -> (usize, usize) {
        (self.anchor.min(self.cursor), self.anchor.max(self.cursor))
    }

    fn has_selection(&self) -> bool {
        self.anchor != self.cursor
    }

    fn set_cursor(&mut self, cursor: usize) {
        self.cursor = cursor;
        self.anchor = cursor;
        self.desired_x = None;
    }

    fn set_selection(&mut self, anchor: usize, cursor: usize) {
        self.anchor = anchor;
        self.cursor = cursor;
        self.desired_x = None;
    }

    fn clear_pending(&mut self) {
        self.pending_style = None;
        self.pending_pos = None;
    }

    fn clamp(&mut self, len: usize) {
        self.cursor = self.cursor.min(len);
        self.anchor = self.anchor.min(len);
        if self.pending_pos.is_some_and(|pos| pos > len) {
            self.clear_pending();
        }
    }
}

fn record_undo(doc: &RichDoc, state: &mut RichEditorState) {
    state.undo_stack.push(DocSnapshot::capture(doc, state));
    if state.undo_stack.len() > 200 {
        state.undo_stack.remove(0);
    }
    state.redo_stack.clear();
}

fn push_undo_snapshot(snapshot: DocSnapshot, state: &mut RichEditorState) {
    state.undo_stack.push(snapshot);
    if state.undo_stack.len() > 200 {
        state.undo_stack.remove(0);
    }
    state.redo_stack.clear();
}

fn undo_redo(doc: &mut RichDoc, state: &mut RichEditorState, redo: bool) -> bool {
    let snapshot = if redo {
        state.redo_stack.pop()
    } else {
        state.undo_stack.pop()
    };
    let Some(snapshot) = snapshot else {
        return false;
    };
    let current = DocSnapshot::capture(doc, state);
    if redo {
        state.undo_stack.push(current);
    } else {
        state.redo_stack.push(current);
    }
    snapshot.restore(doc, state);
    true
}

impl RichDoc {
    pub fn from_plain(text: impl Into<String>) -> Self {
        let text = text.into();
        let line_count = line_count(&text);
        Self {
            text,
            styles: Vec::new(),
            blocks: vec![BlockKind::Paragraph; line_count],
            links: Vec::new(),
            images: Vec::new(),
        }
    }

    pub fn style_phrase(&mut self, phrase: &str, style: InlineStyle) {
        let chars: Vec<char> = self.text.chars().collect();
        let needle: Vec<char> = phrase.chars().collect();
        if needle.is_empty() || needle.len() > chars.len() {
            return;
        }
        if let Some(pos) = chars
            .windows(needle.len())
            .position(|w| w == needle.as_slice())
        {
            self.styles.push(StyleRange {
                start: pos,
                end: pos + needle.len(),
                style,
            });
            normalize_styles(&mut self.styles);
        }
    }

    pub fn ensure_blocks(&mut self) {
        let needed = line_count(&self.text);
        if self.blocks.len() < needed {
            self.blocks.resize(needed, BlockKind::Paragraph);
        } else {
            self.blocks.truncate(needed);
        }
        if self.blocks.is_empty() {
            self.blocks.push(BlockKind::Paragraph);
        }
    }

    fn handle_text_change(&mut self, old_text: &str, state: &mut RichEditorState) {
        let old_chars: Vec<char> = old_text.chars().collect();
        let new_chars: Vec<char> = self.text.chars().collect();
        if old_chars == new_chars {
            return;
        }

        let old_count = old_chars.len();
        let new_count = new_chars.len();

        let mut prefix = 0usize;
        while prefix < old_count && prefix < new_count && old_chars[prefix] == new_chars[prefix] {
            prefix += 1;
        }
        let mut suffix = 0usize;
        while suffix < old_count - prefix
            && suffix < new_count - prefix
            && old_chars[old_count - 1 - suffix] == new_chars[new_count - 1 - suffix]
        {
            suffix += 1;
        }
        let old_end = old_count - suffix;
        let new_end = new_count - suffix;
        let delete_len = old_end - prefix;
        let insert_len = new_end - prefix;
        let delta = new_count as isize - old_count as isize;

        let deleted_chars = &old_chars[prefix..old_end];
        let inserted_chars = &new_chars[prefix..new_end];
        let deleted_newlines = deleted_chars.iter().filter(|&&c| c == '\n').count();
        let inserted_newlines = inserted_chars.iter().filter(|&&c| c == '\n').count();

        // Keep block styles aligned with logical lines.
        let old_line_count = line_count(old_text);
        if self.blocks.len() < old_line_count {
            self.blocks.resize(old_line_count, BlockKind::Paragraph);
        } else {
            self.blocks.truncate(old_line_count.max(1));
        }
        let line_at_prefix = line_index_at_char(old_text, prefix);
        if inserted_newlines > deleted_newlines {
            let extra = inserted_newlines - deleted_newlines;
            let inherited = match self
                .blocks
                .get(line_at_prefix)
                .copied()
                .unwrap_or(BlockKind::Paragraph)
            {
                BlockKind::Bullet => BlockKind::Bullet,
                BlockKind::Numbered => BlockKind::Numbered,
                BlockKind::Quote => BlockKind::Quote,
                _ => BlockKind::Paragraph,
            };
            for i in 0..extra {
                let idx = (line_at_prefix + 1 + i).min(self.blocks.len());
                self.blocks.insert(idx, inherited);
            }
        } else if deleted_newlines > inserted_newlines {
            let remove = deleted_newlines - inserted_newlines;
            for _ in 0..remove {
                let idx = line_at_prefix + 1;
                if idx < self.blocks.len() {
                    self.blocks.remove(idx);
                } else if self.blocks.len() > 1 {
                    self.blocks.pop();
                }
            }
        }
        let new_line_count = line_count(&self.text);
        self.blocks.resize(new_line_count, BlockKind::Paragraph);
        if self.blocks.is_empty() {
            self.blocks.push(BlockKind::Paragraph);
        }

        // Style inherited by newly typed text.
        let mut inherited_style = if prefix > 0 {
            style_at(&self.styles, prefix - 1)
        } else if prefix < old_count {
            style_at(&self.styles, prefix)
        } else {
            InlineStyle::default()
        };
        let mut used_pending = false;
        if let Some(pos) = state.pending_pos {
            if pos == prefix && insert_len > 0 {
                if let Some(pending) = state.pending_style {
                    inherited_style = pending;
                    used_pending = true;
                }
            }
        }

        let mut updated = Vec::with_capacity(self.styles.len() + 1);
        for r in &self.styles {
            if r.end <= prefix {
                updated.push(r.clone());
            } else if r.start >= old_end {
                let start = (r.start as isize + delta).max(0) as usize;
                let end = (r.end as isize + delta).max(0) as usize;
                if end > start {
                    updated.push(StyleRange {
                        start,
                        end,
                        style: r.style,
                    });
                }
            } else {
                if r.start < prefix {
                    updated.push(StyleRange {
                        start: r.start,
                        end: prefix,
                        style: r.style,
                    });
                }
                if r.end > old_end {
                    let start = (old_end as isize + delta).max(0) as usize;
                    let end = (r.end as isize + delta).max(0) as usize;
                    if end > start {
                        updated.push(StyleRange {
                            start,
                            end,
                            style: r.style,
                        });
                    }
                }
            }
        }
        if insert_len > 0 && inherited_style.any() {
            updated.push(StyleRange {
                start: prefix,
                end: prefix + insert_len,
                style: inherited_style,
            });
        }
        self.styles = updated;
        normalize_styles(&mut self.styles);
        let new_len = new_count;
        for r in &mut self.styles {
            r.start = r.start.min(new_len);
            r.end = r.end.min(new_len);
        }
        self.styles.retain(|r| r.end > r.start && r.style.any());

        // Keep link ranges pointing at the right characters.
        let inherited_link =
            if insert_len > 0 && old_chars.get(prefix.wrapping_sub(1)) != Some(&'\n') {
                let mut inherited = None;
                if prefix > 0 {
                    if let Some(link) = link_at(&self.links, prefix - 1) {
                        inherited = Some(link.url.clone());
                    }
                }
                if inherited.is_none() && prefix < old_count {
                    if let Some(link) = link_at(&self.links, prefix) {
                        inherited = Some(link.url.clone());
                    }
                }
                inherited
            } else {
                None
            };
        let mut updated_links = Vec::with_capacity(self.links.len() + 1);
        for link in &self.links {
            if link.end <= prefix {
                updated_links.push(link.clone());
            } else if link.start >= old_end {
                let start = (link.start as isize + delta).max(0) as usize;
                let end = (link.end as isize + delta).max(0) as usize;
                if end > start {
                    updated_links.push(LinkRange {
                        start,
                        end,
                        url: link.url.clone(),
                    });
                }
            } else {
                if link.start < prefix {
                    updated_links.push(LinkRange {
                        start: link.start,
                        end: prefix,
                        url: link.url.clone(),
                    });
                }
                if link.end > old_end {
                    let start = (old_end as isize + delta).max(0) as usize;
                    let end = (link.end as isize + delta).max(0) as usize;
                    if end > start {
                        updated_links.push(LinkRange {
                            start,
                            end,
                            url: link.url.clone(),
                        });
                    }
                }
            }
        }
        if insert_len > 0 {
            if let Some(url) = inherited_link {
                let inserted = &new_chars[prefix..prefix + insert_len];
                let linked_len = inserted
                    .iter()
                    .position(|&c| c == '\n')
                    .unwrap_or(inserted.len());
                if linked_len > 0 {
                    updated_links.push(LinkRange {
                        start: prefix,
                        end: prefix + linked_len,
                        url,
                    });
                }
            }
        }
        self.links = updated_links;
        normalize_links(&mut self.links);
        for link in &mut self.links {
            link.start = link.start.min(new_len);
            link.end = link.end.min(new_len);
        }
        self.links
            .retain(|link| link.end > link.start && !link.url.trim().is_empty());

        if used_pending {
            state.pending_style = None;
            state.pending_pos = None;
        }
        let _ = delete_len;
    }
}

// ---------------------------------------------------------------------------
// Paste and clipboard handling
// ---------------------------------------------------------------------------

/// Handles image paste and image file drops before egui processes the raw input.
///
/// egui's `TextEdit` only receives clipboard text, so clipboard bitmaps have to be
/// read directly from the OS clipboard. When the clipboard only contains an image,
/// egui-winit emits no paste event; in that case the key-release of Ctrl/Cmd+V is
/// used to know that the user asked to paste.
pub fn handle_paste_input(
    raw_input: &mut egui::RawInput,
    doc: &mut RichDoc,
    state: &mut RichEditorState,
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
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Dropped image".to_owned());
            doc.images.push(RichImage { source, alt });
        }
    }

    if !state.editor_focused {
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
                doc.images.push(RichImage {
                    source,
                    alt: "Pasted image".to_owned(),
                });
                inserted = true;
                false
            } else {
                true
            }
        });
        if paste_event_seen {
            if inserted {
                state.focus_editor = true;
            }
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
            doc.images.push(RichImage {
                source,
                alt: "Pasted image".to_owned(),
            });
            state.focus_editor = true;
        }
    }
}

fn clipboard_image_source() -> Result<Option<String>, String> {
    let mut clipboard = arboard::Clipboard::new()
        .map_err(|err| format!("Could not access the clipboard: {err}"))?;
    if let Ok(image) = clipboard.get_image() {
        return encode_clipboard_image(image).map(Some);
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
            return Ok(Some(source));
        }
    }
    Ok(None)
}

fn encode_clipboard_image(image: arboard::ImageData<'_>) -> Result<String, String> {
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
    Ok(format!("data:image/png;base64,{}", encode_base64(&png)))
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
// Style helpers
// ---------------------------------------------------------------------------

fn line_count(text: &str) -> usize {
    text.chars().filter(|&c| c == '\n').count() + 1
}

fn line_index_at_char(text: &str, char_idx: usize) -> usize {
    text.chars().take(char_idx).filter(|&c| c == '\n').count()
}

fn style_at(styles: &[StyleRange], pos: usize) -> InlineStyle {
    let mut style = InlineStyle::default();
    for r in styles {
        if r.start <= pos && pos < r.end {
            style = style.merge(r.style);
        }
    }
    style
}

fn style_at_cursor(styles: &[StyleRange], text_len: usize, cursor: usize) -> InlineStyle {
    if text_len == 0 {
        return InlineStyle::default();
    }
    if cursor < text_len {
        style_at(styles, cursor)
    } else {
        style_at(styles, text_len - 1)
    }
}

fn link_at(links: &[LinkRange], pos: usize) -> Option<&LinkRange> {
    links
        .iter()
        .find(|link| link.start <= pos && pos < link.end)
}

fn normalize_links(links: &mut Vec<LinkRange>) {
    links.retain(|link| link.end > link.start && !link.url.trim().is_empty());
    links.sort_by_key(|link| (link.start, link.end));
    let mut result: Vec<LinkRange> = Vec::new();
    for link in links.drain(..) {
        if let Some(last) = result.last_mut() {
            if last.end >= link.start && last.url == link.url {
                last.end = last.end.max(link.end);
                continue;
            }
            if last.end > link.start {
                if link.start <= last.start {
                    result.pop();
                } else {
                    last.end = link.start;
                }
            }
        }
        result.push(link);
    }
    *links = result;
}

fn normalize_styles(styles: &mut Vec<StyleRange>) {
    if styles.is_empty() {
        return;
    }
    let mut boundaries = Vec::with_capacity(styles.len() * 2);
    for r in styles.iter() {
        if r.end > r.start && r.style.any() {
            boundaries.push(r.start);
            boundaries.push(r.end);
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    let old = styles.clone();
    let mut result: Vec<StyleRange> = Vec::new();
    for pair in boundaries.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if end <= start {
            continue;
        }
        let mut style = InlineStyle::default();
        for r in &old {
            if r.start <= start && end <= r.end {
                style = style.merge(r.style);
            }
        }
        if !style.any() {
            continue;
        }
        if let Some(last) = result.last_mut() {
            if last.end == start && last.style == style {
                last.end = end;
                continue;
            }
        }
        result.push(StyleRange { start, end, style });
    }
    *styles = result;
}

fn apply_style_range(
    styles: &mut Vec<StyleRange>,
    start: usize,
    end: usize,
    attr: InlineAttr,
    on: bool,
) {
    if end <= start {
        return;
    }
    let mut boundaries = vec![start, end];
    for r in styles.iter() {
        if r.end > start && r.start < end {
            boundaries.push(r.start.max(start));
            boundaries.push(r.end.min(end));
        } else if r.end <= start || r.start >= end {
            boundaries.push(r.start);
            boundaries.push(r.end);
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    let old = styles.clone();
    let mut result: Vec<StyleRange> = Vec::new();
    for pair in boundaries.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if b <= a {
            continue;
        }
        let mut style = InlineStyle::default();
        for r in &old {
            if r.start <= a && b <= r.end {
                style = style.merge(r.style);
            }
        }
        if a >= start && b <= end {
            style.set(attr, on);
        }
        if !style.any() {
            continue;
        }
        if let Some(last) = result.last_mut() {
            if last.end == a && last.style == style {
                last.end = b;
                continue;
            }
        }
        result.push(StyleRange {
            start: a,
            end: b,
            style,
        });
    }
    *styles = result;
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_range_at(text: &str, cursor: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let mut idx = cursor.min(chars.len());
    if idx == chars.len() {
        if !is_word_char(chars[idx - 1]) {
            return None;
        }
        idx -= 1;
    } else if !is_word_char(chars[idx]) {
        if idx > 0 && is_word_char(chars[idx - 1]) {
            idx -= 1;
        } else {
            return None;
        }
    }
    let mut start = idx;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    let mut end = idx + 1;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }
    Some((start, end))
}

fn selection_all_has(doc: &RichDoc, state: &RichEditorState, attr: InlineAttr) -> bool {
    let text_len = doc.text.chars().count();
    let (start, end) = state.selection_bounds();
    let (start, end) = (start.min(text_len), end.min(text_len));
    if end > start {
        return (start..end).all(|i| style_at(&doc.styles, i).get(attr));
    }
    let cursor = start;
    if let Some((ws, we)) = word_range_at(&doc.text, cursor) {
        return (ws..we).all(|i| style_at(&doc.styles, i).get(attr));
    }
    if let Some(pending) = state.pending_style {
        return pending.get(attr);
    }
    style_at_cursor(&doc.styles, text_len, cursor).get(attr)
}

fn toggle_inline(doc: &mut RichDoc, state: &mut RichEditorState, attr: InlineAttr) {
    let text_len = doc.text.chars().count();
    let (start, end) = state.selection_bounds();
    let (start, end) = (start.min(text_len), end.min(text_len));
    if end > start {
        let active = (start..end).all(|i| style_at(&doc.styles, i).get(attr));
        record_undo(doc, state);
        apply_style_range(&mut doc.styles, start, end, attr, !active);
        state.focus_editor = true;
        return;
    }
    let cursor = start;
    if let Some((ws, we)) = word_range_at(&doc.text, cursor) {
        let active = (ws..we).all(|i| style_at(&doc.styles, i).get(attr));
        record_undo(doc, state);
        apply_style_range(&mut doc.styles, ws, we, attr, !active);
        state.focus_editor = true;
        return;
    }
    let current = state
        .pending_style
        .unwrap_or_else(|| style_at_cursor(&doc.styles, text_len, cursor));
    let mut next = current;
    next.set(attr, !current.get(attr));
    if next.any() {
        state.pending_style = Some(next);
        state.pending_pos = Some(cursor);
    } else {
        state.pending_style = None;
        state.pending_pos = None;
    }
    state.focus_editor = true;
}

fn active_line_kind(doc: &mut RichDoc, state: &RichEditorState) -> BlockKind {
    doc.ensure_blocks();
    let text_len = doc.text.chars().count();
    let cursor = state.cursor.min(text_len);
    let line = line_index_at_char(&doc.text, cursor);
    doc.blocks
        .get(line)
        .copied()
        .unwrap_or(BlockKind::Paragraph)
}

fn toggle_block(doc: &mut RichDoc, state: &mut RichEditorState, kind: BlockKind) {
    doc.ensure_blocks();
    let text_len = doc.text.chars().count();
    let (start, end) = state.selection_bounds();
    let start = start.min(text_len);
    let end = end.min(text_len);
    let start_line = line_index_at_char(&doc.text, start).min(doc.blocks.len().saturating_sub(1));
    let mut end_line = line_index_at_char(&doc.text, end).min(doc.blocks.len().saturating_sub(1));
    if end > start && end_line > start_line {
        let at_line_start = end > 0 && doc.text.chars().nth(end - 1).is_some_and(|c| c == '\n');
        if at_line_start {
            end_line = end_line.saturating_sub(1);
        }
    }
    let all_are_kind = (start_line..=end_line).all(|line| doc.blocks.get(line) == Some(&kind));
    let new_kind = if all_are_kind {
        BlockKind::Paragraph
    } else {
        kind
    };
    record_undo(doc, state);
    for line in start_line..=end_line {
        if let Some(slot) = doc.blocks.get_mut(line) {
            *slot = new_kind;
        }
    }
    state.focus_editor = true;
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

pub fn rich_text_editor(ui: &mut Ui, doc: &mut RichDoc, state: &mut RichEditorState) {
    doc.ensure_blocks();

    let bold_active = selection_all_has(doc, state, InlineAttr::Bold);
    let italic_active = selection_all_has(doc, state, InlineAttr::Italic);
    let code_active = selection_all_has(doc, state, InlineAttr::Code);
    let active_block = active_line_kind(doc, state);
    let link_active = selection_link_url(doc, state).is_some();

    Frame::new()
        .fill(FIELD_SOFT)
        .corner_radius(10)
        .inner_margin(Margin::symmetric(6, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

                if format_button(
                    ui,
                    ui.make_persistent_id("rt_bold"),
                    "B",
                    30.0,
                    bold_active,
                    "bold",
                ) {
                    toggle_inline(doc, state, InlineAttr::Bold);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_italic"),
                    "I",
                    30.0,
                    italic_active,
                    "italic",
                ) {
                    toggle_inline(doc, state, InlineAttr::Italic);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_code"),
                    "<>",
                    34.0,
                    code_active,
                    "code",
                ) {
                    toggle_inline(doc, state, InlineAttr::Code);
                }
                ui.add_space(4.0);
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_h1"),
                    "H1",
                    34.0,
                    active_block == BlockKind::Heading1,
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Heading1);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_h2"),
                    "H2",
                    34.0,
                    active_block == BlockKind::Heading2,
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Heading2);
                }
                ui.add_space(4.0);
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_bullet"),
                    "• List",
                    58.0,
                    active_block == BlockKind::Bullet,
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Bullet);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_numbered"),
                    "1. List",
                    58.0,
                    active_block == BlockKind::Numbered,
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Numbered);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_quote"),
                    "Quote",
                    52.0,
                    active_block == BlockKind::Quote,
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Quote);
                }
                ui.add_space(4.0);
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_link"),
                    "Link",
                    46.0,
                    link_active,
                    "plain",
                ) {
                    open_link_draft(doc, state);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_image"),
                    "Image",
                    54.0,
                    state.image_draft.is_some(),
                    "plain",
                ) {
                    state.link_draft = None;
                    state.image_draft = Some(ImageDraft::default());
                }
            });
        });

    if state.link_draft.is_some() {
        ui.add_space(8.0);
        let action = if let Some(draft) = state.link_draft.as_mut() {
            render_link_panel(ui, draft)
        } else {
            LinkPanelAction::None
        };
        match action {
            LinkPanelAction::Apply => {
                let mut draft = state.link_draft.take().unwrap_or_default();
                if !apply_link_draft(doc, state, &mut draft) {
                    state.link_draft = Some(draft);
                }
            }
            LinkPanelAction::Remove => {
                if let Some(draft) = state.link_draft.take() {
                    remove_link_range(doc, state, draft.start, draft.end);
                    state.focus_editor = true;
                }
            }
            LinkPanelAction::Cancel => {
                state.link_draft = None;
                state.focus_editor = true;
            }
            LinkPanelAction::None => {}
        }
    }

    if state.image_draft.is_some() {
        ui.add_space(8.0);
        let action = if let Some(draft) = state.image_draft.as_mut() {
            render_image_panel(ui, draft)
        } else {
            ImagePanelAction::None
        };
        match action {
            ImagePanelAction::Add => {
                let mut draft = state.image_draft.take().unwrap_or_default();
                let source = draft.source.trim().to_owned();
                if source.is_empty() {
                    draft.error = Some("Enter an image path or URL".to_owned());
                    state.image_draft = Some(draft);
                } else {
                    let ctx = ui.ctx().clone();
                    match load_image_cached(&ctx, &source, &mut state.image_cache) {
                        CachedImage::Ready(_) => {
                            doc.images.push(RichImage {
                                source,
                                alt: draft.alt.trim().to_owned(),
                            });
                            state.image_draft = None;
                            state.focus_editor = true;
                        }
                        CachedImage::Error(message) => {
                            draft.error = Some(message);
                            state.image_draft = Some(draft);
                        }
                    }
                }
            }
            ImagePanelAction::PasteClipboard => {
                let mut draft = state.image_draft.take().unwrap_or_default();
                let alt = if draft.alt.trim().is_empty() {
                    "Pasted image".to_owned()
                } else {
                    draft.alt.trim().to_owned()
                };
                match clipboard_image_source() {
                    Ok(Some(source)) => {
                        doc.images.push(RichImage { source, alt });
                        state.image_draft = None;
                        state.focus_editor = true;
                    }
                    Ok(None) => {
                        draft.error = Some("Clipboard does not contain an image".to_owned());
                        state.image_draft = Some(draft);
                    }
                    Err(message) => {
                        draft.error = Some(message);
                        state.image_draft = Some(draft);
                    }
                }
            }
            ImagePanelAction::Cancel => {
                state.image_draft = None;
                state.focus_editor = true;
            }
            ImagePanelAction::None => {}
        }
    }

    ui.add_space(8.0);
    rich_editor_canvas(ui, doc, state);

    if !doc.images.is_empty() {
        ui.add_space(10.0);
        ui.label(RichText::new("IMAGES").font(semibold(9.5)).color(MUTED));
        ui.add_space(4.0);

        let ctx = ui.ctx().clone();
        let images = doc.images.clone();
        let mut remove_index = None;
        for (idx, image) in images.iter().enumerate() {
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
                                    .max_height(190.0)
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
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let caption = if image.alt.trim().is_empty() {
                            truncate_source(&image.source)
                        } else {
                            format!("{} · {}", image.alt.trim(), truncate_source(&image.source))
                        };
                        ui.label(RichText::new(caption).font(regular(11.0)).color(MUTED));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if panel_button(ui, "Remove", false, true) {
                                remove_index = Some(idx);
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }
        if let Some(idx) = remove_index {
            if idx < doc.images.len() {
                doc.images.remove(idx);
            }
        }
    }
}

fn rich_editor_canvas(ui: &mut Ui, doc: &mut RichDoc, state: &mut RichEditorState) {
    let editor_id = ui.make_persistent_id("rich_description_editor");
    if state.focus_editor {
        ui.memory_mut(|mem| mem.request_focus(editor_id));
        state.focus_editor = false;
    }

    doc.ensure_blocks();
    let char_len = doc.text.chars().count();
    state.clamp(char_len);

    let available_width = ui.available_width();
    let left_pad = 32.0;
    let right_pad = 12.0;
    let top_pad = 10.0;
    let bottom_pad = 10.0;
    let wrap_width = (available_width - left_pad - right_pad).max(80.0);

    let mut galley = build_rich_galley(
        ui,
        &doc.text,
        &doc.styles,
        &doc.blocks,
        &doc.links,
        wrap_width,
    );
    let row_height = ui.fonts_mut(|fonts| fonts.row_height(&regular(14.0)));
    let min_text_height = row_height * 7.0;
    let widget_height = galley.size().y.max(min_text_height) + top_pad + bottom_pad;
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(available_width, widget_height),
        Sense::click_and_drag(),
    );
    let galley_pos = pos2(rect.left() + left_pad, rect.top() + top_pad);

    let mut has_focus = ui.memory(|mem| mem.has_focus(editor_id));
    let mut doc_changed = false;

    let pointer_pos = ui.input(|i| i.pointer.interact_pos());
    let primary_pressed = ui.input(|i| i.pointer.primary_pressed());
    let primary_down = ui.input(|i| i.pointer.primary_down());
    let primary_released = ui.input(|i| i.pointer.primary_released());
    let shift_held = ui.input(|i| i.modifiers.shift);
    let primary_clicked = response.clicked_by(egui::PointerButton::Primary);

    if primary_pressed {
        if let Some(pos) = pointer_pos {
            if rect.contains(pos) {
                ui.memory_mut(|mem| mem.request_focus(editor_id));
                has_focus = true;
                let idx = cursor_index_from_pos(&galley, galley_pos, pos, char_len);
                state.dragging = true;
                state.desired_x = None;
                if shift_held {
                    state.cursor = idx;
                } else {
                    state.set_cursor(idx);
                }
                state.clear_pending();
            } else {
                state.dragging = false;
            }
        }
    } else if primary_down && state.dragging {
        if let Some(pos) = pointer_pos {
            let idx = cursor_index_from_pos(&galley, galley_pos, pos, char_len);
            state.cursor = idx;
            state.desired_x = None;
        }
    }
    if primary_released {
        state.dragging = false;
    }

    if response.double_clicked_by(egui::PointerButton::Primary) && has_focus {
        if let Some(pos) = pointer_pos {
            let idx = cursor_index_from_pos(&galley, galley_pos, pos, char_len);
            if let Some((start, end)) = word_range_at(&doc.text, idx) {
                state.set_selection(start, end);
            }
        }
    }

    if has_focus {
        let events = ui.input(|i| i.events.clone());
        for event in events {
            match event {
                Event::Text(text) => {
                    if insert_text(doc, state, &text) {
                        doc_changed = true;
                    }
                }
                Event::Paste(text) => {
                    if insert_text(doc, state, &text) {
                        doc_changed = true;
                    }
                }
                Event::Copy => {
                    copy_selection(ui, doc, state, false);
                }
                Event::Cut => {
                    if copy_selection(ui, doc, state, true) {
                        doc_changed = true;
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if handle_editor_key(doc, state, &galley, key, modifiers) {
                        doc_changed = true;
                    }
                }
                _ => {}
            }
        }
    }

    if doc_changed {
        doc.ensure_blocks();
        let new_char_len = doc.text.chars().count();
        state.clamp(new_char_len);
        galley = build_rich_galley(
            ui,
            &doc.text,
            &doc.styles,
            &doc.blocks,
            &doc.links,
            wrap_width,
        );
        let new_height = galley.size().y.max(min_text_height) + top_pad + bottom_pad;
        if (new_height - widget_height).abs() > 0.5 {
            ui.ctx().request_repaint();
        }
    }

    let char_len = doc.text.chars().count();
    state.clamp(char_len);

    let hovered_link = ui.input(|i| i.pointer.hover_pos()).and_then(|pos| {
        if rect.contains(pos) {
            link_url_at_pointer(&galley, galley_pos, &doc.links, pos)
        } else {
            None
        }
    });
    if let Some(url) = hovered_link {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        if primary_clicked {
            open_link_url(ui.ctx(), &url);
        }
    } else if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }

    let painter = ui.painter_at(rect);
    let fill = Color32::from_rgb(0xFB, 0xF9, 0xF6);
    let border = if has_focus {
        Stroke::new(1.5, ACCENT)
    } else {
        Stroke::new(1.0, BORDER_STRONG)
    };
    if has_focus {
        ui.painter().rect_stroke(
            rect.expand(3.0),
            15.0,
            Stroke::new(3.0, alpha(ACCENT, 26)),
            StrokeKind::Outside,
        );
    }
    painter.rect(rect, 12.0, fill, border, StrokeKind::Inside);

    let (sel_start, sel_end) = state.selection_bounds();
    if sel_end > sel_start {
        paint_selection(
            &painter,
            &galley,
            galley_pos,
            sel_start.min(char_len),
            sel_end.min(char_len),
            ui.visuals().selection.bg_fill,
        );
    }

    paint_gutter(&painter, &doc.blocks, &galley, galley_pos, rect);
    if doc.text.is_empty() {
        painter.text(
            galley_pos,
            Align2::LEFT_TOP,
            "Write a description…",
            regular(14.0),
            FAINT,
        );
    }
    painter.galley(galley_pos, galley.clone(), INK);

    if has_focus {
        let caret_rect = if doc.text.is_empty() {
            Rect::from_min_size(galley_pos, Vec2::new(1.0, row_height))
        } else {
            let local = galley.pos_from_cursor(CCursor::new(state.cursor.min(char_len)));
            Rect::from_min_max(
                pos2(galley_pos.x + local.min.x, galley_pos.y + local.min.y),
                pos2(galley_pos.x + local.max.x, galley_pos.y + local.max.y),
            )
        };
        let caret = Rect::from_min_max(
            pos2(caret_rect.left() - 0.75, caret_rect.top() + 1.0),
            pos2(caret_rect.left() + 0.75, caret_rect.bottom() - 1.0),
        );
        painter.rect_filled(caret, 1.0, INK);
    }

    state.editor_focused = has_focus;
    if !has_focus {
        state.paste_consumed = false;
        state.dragging = false;
    }
}

fn cursor_index_from_pos(galley: &Galley, galley_pos: Pos2, pos: Pos2, char_len: usize) -> usize {
    let local = Vec2::new(pos.x - galley_pos.x, pos.y - galley_pos.y);
    galley.cursor_from_pos(local).index.0.min(char_len)
}

fn insert_text(doc: &mut RichDoc, state: &mut RichEditorState, text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let normalized = if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.to_owned()
    };
    let len = doc.text.chars().count();
    state.clamp(len);
    let (start, end) = state.selection_bounds();
    let start = start.min(len);
    let end = end.min(len).max(start);
    record_undo(doc, state);
    replace_char_range(doc, start, end, &normalized, state);
    let cursor = start + normalized.chars().count();
    state.set_cursor(cursor);
    true
}

fn delete_range(doc: &mut RichDoc, state: &mut RichEditorState, start: usize, end: usize) -> bool {
    let len = doc.text.chars().count();
    let start = start.min(len);
    let end = end.min(len).max(start);
    if end <= start {
        return false;
    }
    record_undo(doc, state);
    replace_char_range(doc, start, end, "", state);
    state.set_cursor(start);
    true
}

fn copy_selection(ui: &Ui, doc: &mut RichDoc, state: &mut RichEditorState, cut: bool) -> bool {
    let len = doc.text.chars().count();
    state.clamp(len);
    let (start, end) = state.selection_bounds();
    if end <= start {
        return false;
    }
    ui.ctx().copy_text(slice_chars(&doc.text, start..end));
    if cut {
        delete_range(doc, state, start, end)
    } else {
        false
    }
}

fn handle_editor_key(
    doc: &mut RichDoc,
    state: &mut RichEditorState,
    galley: &Galley,
    key: Key,
    modifiers: egui::Modifiers,
) -> bool {
    let len = doc.text.chars().count();
    state.clamp(len);
    let command = modifiers.command;
    match key {
        Key::Escape => false,
        Key::Enter => {
            if command {
                return false;
            }
            insert_text(doc, state, "\n")
        }
        Key::Backspace => {
            if state.has_selection() {
                let (start, end) = state.selection_bounds();
                return delete_range(doc, state, start, end);
            }
            if state.cursor == 0 {
                return false;
            }
            let start = if command {
                previous_word_boundary(&doc.text, state.cursor)
            } else {
                state.cursor - 1
            };
            delete_range(doc, state, start, state.cursor)
        }
        Key::Delete => {
            if state.has_selection() {
                let (start, end) = state.selection_bounds();
                return delete_range(doc, state, start, end);
            }
            if state.cursor >= len {
                return false;
            }
            let end = if command {
                next_word_boundary(&doc.text, state.cursor)
            } else {
                state.cursor + 1
            };
            delete_range(doc, state, state.cursor, end)
        }
        Key::ArrowLeft => {
            let target = if command {
                previous_word_boundary(&doc.text, state.cursor)
            } else {
                state.cursor.saturating_sub(1)
            };
            if modifiers.shift {
                state.cursor = target;
                state.desired_x = None;
            } else if state.has_selection() {
                let (start, _) = state.selection_bounds();
                state.set_cursor(start);
            } else {
                state.set_cursor(target);
            }
            state.clear_pending();
            false
        }
        Key::ArrowRight => {
            let target = if command {
                next_word_boundary(&doc.text, state.cursor)
            } else {
                (state.cursor + 1).min(len)
            };
            if modifiers.shift {
                state.cursor = target;
                state.desired_x = None;
            } else if state.has_selection() {
                let (_, end) = state.selection_bounds();
                state.set_cursor(end);
            } else {
                state.set_cursor(target);
            }
            state.clear_pending();
            false
        }
        Key::ArrowUp | Key::ArrowDown => {
            let caret = galley.pos_from_cursor(CCursor::new(state.cursor.min(len)));
            let x = *state.desired_x.get_or_insert(caret.left());
            let y = if key == Key::ArrowUp {
                caret.top() - 1.0
            } else {
                caret.bottom() + 1.0
            };
            let new_cursor = galley.cursor_from_pos(Vec2::new(x, y)).index.0.min(len);
            if modifiers.shift {
                state.cursor = new_cursor;
                state.desired_x = Some(x);
            } else {
                state.set_cursor(new_cursor);
                state.desired_x = Some(x);
            }
            state.clear_pending();
            false
        }
        Key::Home => {
            let (line_start, _) = line_bounds_at_char(&doc.text, state.cursor);
            let target = if command { 0 } else { line_start };
            if modifiers.shift {
                state.cursor = target;
                state.desired_x = None;
            } else {
                state.set_cursor(target);
            }
            state.clear_pending();
            false
        }
        Key::End => {
            let (_, line_end) = line_bounds_at_char(&doc.text, state.cursor);
            let target = if command { len } else { line_end };
            if modifiers.shift {
                state.cursor = target;
                state.desired_x = None;
            } else {
                state.set_cursor(target);
            }
            state.clear_pending();
            false
        }
        Key::A if command => {
            state.set_selection(0, len);
            state.clear_pending();
            false
        }
        Key::Z if command => undo_redo(doc, state, modifiers.shift),
        Key::Y if command => undo_redo(doc, state, true),
        _ => false,
    }
}

fn line_bounds_at_char(text: &str, cursor: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let cursor = cursor.min(len);
    let start = chars[..cursor]
        .iter()
        .rposition(|&c| c == '\n')
        .map(|pos| pos + 1)
        .unwrap_or(0);
    let end = chars[cursor..]
        .iter()
        .position(|&c| c == '\n')
        .map(|pos| cursor + pos)
        .unwrap_or(len);
    (start, end)
}

fn previous_word_boundary(text: &str, cursor: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut index = cursor.min(chars.len());
    while index > 0 && chars[index - 1].is_whitespace() {
        index -= 1;
    }
    while index > 0 && is_word_char(chars[index - 1]) {
        index -= 1;
    }
    index
}

fn next_word_boundary(text: &str, cursor: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut index = cursor.min(len);
    while index < len && !is_word_char(chars[index]) && !chars[index].is_whitespace() {
        index += 1;
    }
    while index < len && chars[index].is_whitespace() {
        index += 1;
    }
    while index < len && is_word_char(chars[index]) {
        index += 1;
    }
    index
}

fn paint_selection(
    painter: &egui::Painter,
    galley: &Galley,
    galley_pos: Pos2,
    start: usize,
    end: usize,
    color: Color32,
) {
    if end <= start {
        return;
    }
    let mut char_index = 0usize;
    for placed in &galley.rows {
        let row_left = galley_pos.x + placed.pos.x;
        let row_top = galley_pos.y + placed.pos.y;
        let row_height = placed.row.size.y;
        for glyph in &placed.row.glyphs {
            if char_index >= start && char_index < end {
                let rect = Rect::from_min_size(
                    pos2(row_left + glyph.pos.x, row_top + 1.0),
                    Vec2::new(glyph.advance_width, (row_height - 2.0).max(4.0)),
                );
                painter.rect_filled(rect, 2.0, color);
            }
            char_index += 1;
            if char_index >= end {
                break;
            }
        }
        if placed.ends_with_newline {
            char_index += 1;
        }
        if char_index >= end {
            break;
        }
    }
}

fn format_button(ui: &mut Ui, id: Id, label: &str, width: f32, active: bool, style: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let painter = ui.painter_at(rect);
    let fill = if active {
        ACCENT_SOFT
    } else if hovered {
        CARD
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if active {
        Stroke::new(1.0, alpha(ACCENT, 120))
    } else if hovered {
        Stroke::new(1.0, BORDER)
    } else {
        Stroke::NONE
    };
    painter.rect(rect, 7.0, fill, stroke, StrokeKind::Inside);
    let color = if active {
        ACCENT_TEXT
    } else if hovered {
        INK
    } else {
        MUTED
    };
    let font = match style {
        "bold" => FontId::new(13.5, FontFamily::Name(INTER_BOLD.into())),
        "italic" => FontId::new(13.5, FontFamily::Name(INTER.into())),
        "code" => FontId::new(11.5, FontFamily::Monospace),
        _ => medium(12.0),
    };
    let mut job = LayoutJob::default();
    job.append(
        label,
        0.0,
        TextFormat {
            font_id: font,
            color,
            italics: style == "italic",
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    painter.galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    let _ = id;
    response.clicked()
}

enum LinkPanelAction {
    None,
    Apply,
    Remove,
    Cancel,
}

enum ImagePanelAction {
    None,
    Add,
    PasteClipboard,
    Cancel,
}

fn render_link_panel(ui: &mut Ui, draft: &mut LinkDraft) -> LinkPanelAction {
    let mut action = LinkPanelAction::None;
    Frame::new()
        .fill(BG)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("ADD LINK")
                    .font(semibold(9.5))
                    .color(ACCENT_TEXT),
            );
            ui.add_space(6.0);
            ui.label(RichText::new("TEXT").font(semibold(8.5)).color(MUTED));
            let text_resp = rich_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(&mut draft.text)
                        .frame(Frame::NONE)
                        .hint_text("Link text")
                        .font(regular(13.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(0, 2)),
                )
            });
            if draft.focus == Some(LinkFocus::Text) {
                text_resp.request_focus();
                draft.focus = None;
            }
            ui.add_space(6.0);
            ui.label(RichText::new("URL").font(semibold(8.5)).color(MUTED));
            let url_resp = rich_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(&mut draft.url)
                        .frame(Frame::NONE)
                        .hint_text("https://example.com")
                        .font(regular(13.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(0, 2)),
                )
            });
            if draft.focus == Some(LinkFocus::Url) {
                url_resp.request_focus();
                draft.focus = None;
            }
            if let Some(error) = &draft.error {
                ui.add_space(4.0);
                ui.label(RichText::new(error).font(regular(11.0)).color(DANGER));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if panel_button(ui, "Apply link", true, true) {
                    action = LinkPanelAction::Apply;
                }
                if panel_button(ui, "Remove link", false, true) {
                    action = LinkPanelAction::Remove;
                }
                if panel_button(ui, "Cancel", false, true) {
                    action = LinkPanelAction::Cancel;
                }
            });
        });
    action
}

fn render_image_panel(ui: &mut Ui, draft: &mut ImageDraft) -> ImagePanelAction {
    let mut action = ImagePanelAction::None;
    Frame::new()
        .fill(BG)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("ADD IMAGE")
                    .font(semibold(9.5))
                    .color(ACCENT_TEXT),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("PATH, URL, OR DATA URI")
                    .font(semibold(8.5))
                    .color(MUTED),
            );
            let source_resp = rich_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(&mut draft.source)
                        .frame(Frame::NONE)
                        .hint_text("/path/to/image.png or https://…")
                        .font(regular(13.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(0, 2)),
                )
            });
            if draft.focus {
                source_resp.request_focus();
                draft.focus = false;
            }
            ui.add_space(6.0);
            ui.label(RichText::new("ALT TEXT").font(semibold(8.5)).color(MUTED));
            rich_field(ui, |ui| {
                ui.add(
                    TextEdit::singleline(&mut draft.alt)
                        .frame(Frame::NONE)
                        .hint_text("Optional description")
                        .font(regular(13.5))
                        .text_color(INK)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(0, 2)),
                )
            });
            if let Some(error) = &draft.error {
                ui.add_space(4.0);
                ui.label(RichText::new(error).font(regular(11.0)).color(DANGER));
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new("Tip: you can also paste an image directly with Ctrl+V.")
                    .font(regular(11.0))
                    .color(FAINT),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if panel_button(ui, "Add image", true, true) {
                    action = ImagePanelAction::Add;
                }
                if panel_button(ui, "Paste clipboard", false, true) {
                    action = ImagePanelAction::PasteClipboard;
                }
                if panel_button(ui, "Cancel", false, true) {
                    action = ImagePanelAction::Cancel;
                }
            });
        });
    action
}

fn rich_field(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> egui::Response) -> egui::Response {
    let frame = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(10, 6));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui)
    });
    let response = inner.inner;
    if response.has_focus() {
        let rect = inner.response.rect;
        ui.painter()
            .rect_stroke(rect, 10.0, Stroke::new(1.3, ACCENT), StrokeKind::Inside);
    }
    response
}

fn panel_button(ui: &mut Ui, label: &str, primary: bool, enabled: bool) -> bool {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), semibold(12.0), INK);
    let width = (galley.size().x + 24.0).max(64.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let painter = ui.painter_at(rect);
    let (fill, color, stroke) = if primary {
        if !enabled {
            (FIELD_SOFT, FAINT, Stroke::NONE)
        } else if pressed {
            (ACCENT_PRESSED, WHITE, Stroke::NONE)
        } else if hovered {
            (ACCENT_HOVER, WHITE, Stroke::NONE)
        } else {
            (ACCENT, WHITE, Stroke::NONE)
        }
    } else if hovered {
        (FIELD_SOFT, INK, Stroke::new(1.0, BORDER_STRONG))
    } else {
        (CARD, MUTED, Stroke::new(1.0, BORDER))
    };
    painter.rect(rect, 9.0, fill, stroke, StrokeKind::Inside);
    let galley = painter.layout_no_wrap(label.to_owned(), semibold(12.0), color);
    painter.galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    enabled && response.clicked()
}

fn selection_link_url(doc: &RichDoc, state: &RichEditorState) -> Option<String> {
    let text_len = doc.text.chars().count();
    let (start, end) = state.selection_bounds();
    let start = start.min(text_len);
    let end = end.min(text_len);
    if end > start {
        doc.links
            .iter()
            .find(|link| link.start <= start && end <= link.end)
            .map(|link| link.url.clone())
    } else if text_len > 0 {
        let pos = start.min(text_len - 1);
        link_at(&doc.links, pos)
            .or_else(|| link_at(&doc.links, start))
            .map(|link| link.url.clone())
    } else {
        None
    }
}

fn open_link_draft(doc: &mut RichDoc, state: &mut RichEditorState) {
    let text_len = doc.text.chars().count();
    let (mut start, mut end) = state.selection_bounds();
    start = start.min(text_len);
    end = end.min(text_len);

    let mut existing_url = String::new();
    if end <= start {
        let cursor = start;
        let found = if text_len > 0 {
            link_at(&doc.links, cursor.min(text_len - 1)).or_else(|| link_at(&doc.links, cursor))
        } else {
            None
        };
        if let Some(link) = found {
            start = link.start;
            end = link.end;
            existing_url = link.url.clone();
        }
    } else if let Some(link) = link_at(&doc.links, start) {
        if link.start <= start && end <= link.end {
            existing_url = link.url.clone();
        }
    }

    let had_selection = end > start;
    let original_text = slice_chars(&doc.text, start..end);
    let text = if had_selection {
        original_text.clone()
    } else {
        String::new()
    };
    state.link_draft = Some(LinkDraft {
        start,
        end,
        original_text,
        text,
        url: existing_url,
        had_selection,
        focus: Some(if had_selection {
            LinkFocus::Url
        } else {
            LinkFocus::Text
        }),
        error: None,
    });
    state.image_draft = None;
}

fn apply_link_draft(doc: &mut RichDoc, state: &mut RichEditorState, draft: &mut LinkDraft) -> bool {
    let raw_url = draft.url.trim().to_owned();
    if raw_url.is_empty() {
        draft.error = Some("Enter a URL".to_owned());
        return false;
    }
    let url = if raw_url.contains("://")
        || raw_url.starts_with("mailto:")
        || raw_url.starts_with('/')
        || raw_url.starts_with('#')
        || raw_url.starts_with("file:")
    {
        raw_url
    } else {
        format!("https://{raw_url}")
    };

    let char_len = doc.text.chars().count();
    let start = draft.start.min(char_len);
    let end = draft.end.min(char_len).max(start);
    let mut text = draft.text.clone();
    if text.trim().is_empty() {
        text = if draft.had_selection {
            draft.original_text.clone()
        } else {
            url.clone()
        };
    }
    let current = slice_chars(&doc.text, start..end);
    record_undo(doc, state);
    if start == end || text != current {
        replace_char_range(doc, start, end, &text, state);
    }
    let new_end = start + text.chars().count();
    doc.links
        .retain(|link| link.end <= start || link.start >= new_end);
    doc.links.push(LinkRange {
        start,
        end: new_end,
        url,
    });
    normalize_links(&mut doc.links);
    state.set_cursor(new_end);
    state.clear_pending();
    state.link_draft = None;
    state.focus_editor = true;
    true
}

fn remove_link_range(doc: &mut RichDoc, state: &mut RichEditorState, start: usize, end: usize) {
    let text_len = doc.text.chars().count();
    let start = start.min(text_len);
    let end = end.min(text_len).max(start);
    let before = doc.links.len();
    let snapshot = DocSnapshot::capture(doc, state);
    if end > start {
        doc.links
            .retain(|link| link.end <= start || link.start >= end);
    } else {
        doc.links
            .retain(|link| !(link.start <= start && start <= link.end));
    }
    if doc.links.len() != before {
        push_undo_snapshot(snapshot, state);
        state.focus_editor = true;
    }
    state.link_draft = None;
}

fn replace_char_range(
    doc: &mut RichDoc,
    start: usize,
    end: usize,
    replacement: &str,
    state: &mut RichEditorState,
) {
    let old_text = doc.text.clone();
    let chars: Vec<char> = doc.text.chars().collect();
    let start = start.min(chars.len());
    let end = end.min(chars.len()).max(start);
    let mut new_text = String::new();
    new_text.extend(chars[..start].iter());
    new_text.push_str(replacement);
    new_text.extend(chars[end..].iter());
    doc.text = new_text;
    doc.handle_text_change(&old_text, state);
}

fn slice_chars(text: &str, range: std::ops::Range<usize>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let start = range.start.min(chars.len());
    let end = range.end.min(chars.len()).max(start);
    chars[start..end].iter().collect()
}

fn truncate_source(source: &str) -> String {
    let trimmed = source.trim();
    if trimmed.starts_with("data:") {
        return "embedded image".to_owned();
    }
    if trimmed.chars().count() > 52 {
        let mut out: String = trimmed.chars().take(49).collect();
        out.push_str("...");
        out
    } else {
        trimmed.to_owned()
    }
}

fn load_image_cached(
    ctx: &egui::Context,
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

fn load_image_texture(ctx: &egui::Context, source: &str) -> CachedImage {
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
                    format!("kard-rich-image-{:016x}", hasher.finish()),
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

fn link_url_at_pointer(
    galley: &Galley,
    galley_pos: Pos2,
    links: &[LinkRange],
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
                    if let Some(link) = link_at(links, index) {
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

fn open_link_url(ctx: &egui::Context, url: &str) {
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

fn build_rich_galley(
    ui: &Ui,
    text: &str,
    styles: &[StyleRange],
    blocks: &[BlockKind],
    links: &[LinkRange],
    wrap_width: f32,
) -> Arc<Galley> {
    let char_count = text.chars().count();
    if char_count == 0 {
        let mut job = LayoutJob::simple(String::new(), regular(14.0), INK, wrap_width);
        job.keep_trailing_whitespace = true;
        return ui.fonts_mut(|f| f.layout_job(job));
    }

    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.break_on_newline = true;
    job.keep_trailing_whitespace = true;

    let byte_offsets: Vec<usize> = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()))
        .collect();

    let mut boundaries = vec![0usize, char_count];
    for range in styles {
        let start = range.start.min(char_count);
        let end = range.end.min(char_count);
        if start < end {
            boundaries.push(start);
            boundaries.push(end);
        }
    }
    for link in links {
        let start = link.start.min(char_count);
        let end = link.end.min(char_count);
        if start < end {
            boundaries.push(start);
            boundaries.push(end);
        }
    }
    for (idx, ch) in text.chars().enumerate() {
        if ch == '\n' {
            boundaries.push(idx + 1);
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();

    for pair in boundaries.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if end <= start {
            continue;
        }
        let line = line_index_at_char(text, start);
        let kind = blocks.get(line).copied().unwrap_or(BlockKind::Paragraph);
        let inline = style_at(styles, start);
        let is_link = link_at(links, start).is_some();
        let format = rich_text_format(kind, inline, is_link);
        let slice = &text[byte_offsets[start]..byte_offsets[end]];
        job.append(slice, 0.0, format);
    }

    ui.fonts_mut(|f| f.layout_job(job))
}

fn rich_text_format(kind: BlockKind, inline: InlineStyle, is_link: bool) -> TextFormat {
    let base_size = match kind {
        BlockKind::Heading1 => 20.0,
        BlockKind::Heading2 => 17.0,
        _ => 14.0,
    };
    let base_font = match kind {
        BlockKind::Heading1 => bold(base_size),
        BlockKind::Heading2 => semibold(base_size),
        _ => regular(base_size),
    };
    let font_id = if inline.code {
        FontId::new((base_size - 1.0).max(9.0), FontFamily::Monospace)
    } else if inline.bold {
        match kind {
            BlockKind::Heading1 => bold(base_size),
            _ => semibold(base_size),
        }
    } else {
        base_font
    };
    let color = if is_link {
        LINK_COLOR
    } else if inline.code {
        WARNING_TEXT
    } else if matches!(kind, BlockKind::Quote) {
        mix(INK, MUTED, 0.35)
    } else {
        INK
    };
    let background = if inline.code && !is_link {
        FIELD_SOFT
    } else {
        Color32::TRANSPARENT
    };
    let underline = if is_link {
        Stroke::new(1.2, LINK_COLOR)
    } else {
        Stroke::NONE
    };
    TextFormat {
        font_id,
        color,
        background,
        underline,
        italics: inline.italic || matches!(kind, BlockKind::Quote),
        ..Default::default()
    }
}

fn paint_gutter(
    painter: &Painter,
    blocks: &[BlockKind],
    galley: &Galley,
    galley_pos: Pos2,
    frame_rect: Rect,
) {
    let mut line_idx = 0usize;
    let mut painted_line = usize::MAX;

    for placed in &galley.rows {
        if painted_line != line_idx {
            let kind = blocks
                .get(line_idx)
                .copied()
                .unwrap_or(BlockKind::Paragraph);
            let center_y = galley_pos.y + placed.pos.y + placed.row.size.y * 0.5;
            match kind {
                BlockKind::Bullet => {
                    painter.text(
                        pos2(frame_rect.left() + 15.0, center_y),
                        Align2::CENTER_CENTER,
                        "•",
                        regular(14.0),
                        ACCENT,
                    );
                }
                BlockKind::Numbered => {
                    let n = numbering_index(blocks, line_idx);
                    painter.text(
                        pos2(frame_rect.left() + 25.0, center_y),
                        Align2::RIGHT_CENTER,
                        format!("{n}."),
                        semibold(12.0),
                        ACCENT,
                    );
                }
                BlockKind::Quote => {
                    let y0 = galley_pos.y + placed.pos.y + 2.0;
                    let bar = Rect::from_min_size(
                        pos2(frame_rect.left() + 10.0, y0),
                        Vec2::new(3.0, (placed.row.size.y - 4.0).max(4.0)),
                    );
                    painter.rect_filled(bar, 1.5, alpha(ACCENT, 170));
                }
                _ => {}
            }
            painted_line = line_idx;
        }
        if placed.ends_with_newline {
            line_idx += 1;
        }
    }
}

fn numbering_index(blocks: &[BlockKind], line: usize) -> usize {
    let mut n = 1usize;
    let mut i = line;
    while i > 0 && blocks.get(i - 1) == Some(&BlockKind::Numbered) {
        n += 1;
        i -= 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_inline_styles_on_selection() {
        let mut doc = RichDoc::from_plain("hello world");
        let mut state = RichEditorState {
            anchor: 0,
            cursor: 5,
            ..Default::default()
        };
        toggle_inline(&mut doc, &mut state, InlineAttr::Bold);
        assert!(style_at(&doc.styles, 0).bold);
        assert!(!style_at(&doc.styles, 6).bold);
        toggle_inline(&mut doc, &mut state, InlineAttr::Italic);
        assert!(style_at(&doc.styles, 0).bold);
        assert!(style_at(&doc.styles, 0).italic);
        toggle_inline(&mut doc, &mut state, InlineAttr::Bold);
        assert!(!style_at(&doc.styles, 0).bold);
        assert!(style_at(&doc.styles, 0).italic);
    }

    #[test]
    fn text_edits_track_lines_and_styles() {
        let mut doc = RichDoc::from_plain("first\nsecond");
        doc.styles.push(StyleRange {
            start: 0,
            end: 5,
            style: InlineStyle {
                bold: true,
                ..Default::default()
            },
        });
        let mut state = RichEditorState::default();
        let old = doc.text.clone();
        doc.text = "first\nsecXond".to_owned();
        doc.handle_text_change(&old, &mut state);
        assert_eq!(doc.blocks.len(), 2);
        assert!(style_at(&doc.styles, 0).bold);

        let old = doc.text.clone();
        doc.text = "first\n\nsecond".to_owned();
        doc.handle_text_change(&old, &mut state);
        assert_eq!(doc.blocks.len(), 3);

        let old = doc.text.clone();
        doc.text = "first\nsecond".to_owned();
        doc.handle_text_change(&old, &mut state);
        assert_eq!(doc.blocks.len(), 2);
    }

    #[test]
    fn links_follow_text_edits_and_can_be_removed() {
        let mut doc = RichDoc::from_plain("visit the site today");
        let mut state = RichEditorState {
            anchor: 6,
            cursor: 10,
            ..Default::default()
        };
        open_link_draft(&mut doc, &mut state);
        if let Some(draft) = state.link_draft.as_mut() {
            draft.text = "site".to_owned();
            draft.url = "example.com".to_owned();
        }
        let mut draft = state.link_draft.take().unwrap();
        assert!(apply_link_draft(&mut doc, &mut state, &mut draft));
        assert_eq!(doc.links.len(), 1);
        assert_eq!(doc.links[0].url, "https://example.com");
        assert_eq!(
            slice_chars(&doc.text, doc.links[0].start..doc.links[0].end),
            "site"
        );

        let old = doc.text.clone();
        doc.text = "visit the site today!".to_owned();
        doc.handle_text_change(&old, &mut state);
        assert_eq!(doc.links.len(), 1);

        let doc_len = doc.text.chars().count();
        remove_link_range(&mut doc, &mut state, 0, doc_len);
        assert!(doc.links.is_empty());
    }

    #[test]
    fn base64_roundtrip_for_image_data_uri() {
        let bytes = [0u8, 1, 2, 3, 250, 251, 252, 253];
        let encoded = encode_base64(&bytes);
        assert_eq!(decode_base64(&encoded).unwrap(), bytes);
    }

    #[test]
    fn image_sources_are_detected_from_pasted_text() {
        let data = "data:image/png;base64,AAAA";
        assert_eq!(image_source_from_text(data).as_deref(), Some(data));
        assert_eq!(image_source_from_text("just some text"), None);
        assert_eq!(image_source_from_text("https://example.com/a.png"), None);

        let path = std::env::temp_dir().join(format!(
            "kard-test-{}-{}.png",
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
    fn paste_event_inserts_data_uri_image() {
        let mut doc = RichDoc::from_plain("hello");
        let mut state = RichEditorState {
            editor_focused: true,
            ..Default::default()
        };
        let data = "data:image/png;base64,AAAA";
        let mut input = egui::RawInput {
            events: vec![Event::Paste(data.to_owned())],
            ..Default::default()
        };
        handle_paste_input(&mut input, &mut doc, &mut state);
        assert_eq!(doc.images.len(), 1);
        assert_eq!(doc.images[0].source, data);
        assert!(input.events.is_empty());
        assert_eq!(doc.text, "hello");
    }

    #[test]
    fn pressed_enter_does_not_continue_link_on_next_line() {
        let mut doc = RichDoc::from_plain("link");
        doc.links.push(LinkRange {
            start: 0,
            end: 4,
            url: "https://example.com".to_owned(),
        });
        let mut state = RichEditorState::default();

        let old = doc.text.clone();
        doc.text = "link\n".to_owned();
        doc.handle_text_change(&old, &mut state);
        assert_eq!(doc.links.len(), 1);
        assert_eq!(doc.links[0].end, 4);

        let old = doc.text.clone();
        doc.text = "link\nnext".to_owned();
        doc.handle_text_change(&old, &mut state);
        assert_eq!(doc.links.len(), 1);
        assert_eq!(doc.links[0].end, 4);
    }

    #[test]
    fn inserting_text_replaces_selection_and_keeps_styles() {
        let mut doc = RichDoc::from_plain("hello world");
        doc.styles.push(StyleRange {
            start: 0,
            end: 5,
            style: InlineStyle {
                bold: true,
                ..Default::default()
            },
        });
        let mut state = RichEditorState {
            anchor: 0,
            cursor: 5,
            ..Default::default()
        };
        assert!(insert_text(&mut doc, &mut state, "hi"));
        assert_eq!(doc.text, "hi world");
        assert_eq!(state.cursor, 2);
        assert_eq!(state.anchor, 2);
        assert!(style_at(&doc.styles, 0).bold);
        assert!(style_at(&doc.styles, 1).bold);
    }

    #[test]
    fn deleting_and_undoing_restores_text_and_selection() {
        let mut doc = RichDoc::from_plain("hello world");
        let mut state = RichEditorState {
            anchor: 0,
            cursor: 5,
            ..Default::default()
        };
        assert!(delete_range(&mut doc, &mut state, 0, 5));
        assert_eq!(doc.text, " world");
        assert_eq!(state.cursor, 0);

        assert!(undo_redo(&mut doc, &mut state, false));
        assert_eq!(doc.text, "hello world");
        assert_eq!(state.selection_bounds(), (0, 5));

        assert!(undo_redo(&mut doc, &mut state, true));
        assert_eq!(doc.text, " world");
    }

    #[test]
    fn enter_in_bullet_line_continues_the_list() {
        let mut doc = RichDoc::from_plain("item");
        doc.blocks = vec![BlockKind::Bullet];
        let mut state = RichEditorState {
            anchor: 4,
            cursor: 4,
            ..Default::default()
        };
        assert!(insert_text(&mut doc, &mut state, "\n"));
        assert_eq!(doc.text, "item\n");
        assert_eq!(doc.blocks.len(), 2);
        assert_eq!(doc.blocks[0], BlockKind::Bullet);
        assert_eq!(doc.blocks[1], BlockKind::Bullet);
    }

    #[test]
    fn line_and_word_boundaries_are_computed() {
        assert_eq!(line_bounds_at_char("one\ntwo", 4), (4, 7));
        assert_eq!(line_bounds_at_char("one\ntwo", 3), (0, 3));
        assert_eq!(line_bounds_at_char("one\ntwo", 7), (4, 7));
        assert_eq!(previous_word_boundary("hello big world", 15), 10);
        assert_eq!(previous_word_boundary("hello big world", 9), 6);
        assert_eq!(next_word_boundary("hello big world", 0), 5);
        assert_eq!(next_word_boundary("hello big world", 5), 9);
        assert_eq!(next_word_boundary("hello big world", 9), 15);
    }

    #[test]
    fn editor_renders_with_content_and_empty_description() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        crate::theme::install_style(&ctx);

        let mut doc = RichDoc::from_plain("Heading\n\nItem one\nQuoted");
        doc.blocks = vec![
            BlockKind::Heading1,
            BlockKind::Paragraph,
            BlockKind::Bullet,
            BlockKind::Quote,
        ];
        doc.links.push(LinkRange {
            start: 9,
            end: 17,
            url: "https://example.com".to_owned(),
        });
        let mut state = RichEditorState {
            anchor: 2,
            cursor: 8,
            ..Default::default()
        };
        let mut input = egui::RawInput::default();
        input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(640.0, 480.0)));
        let _ = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                rich_text_editor(ui, &mut doc, &mut state);
            });
        });

        let mut empty = RichDoc::default();
        let mut empty_state = RichEditorState::default();
        let mut input = egui::RawInput::default();
        input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(640.0, 480.0)));
        let _ = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                rich_text_editor(ui, &mut empty, &mut empty_state);
            });
        });
    }

    #[test]
    fn block_toggle_applies_to_active_line() {
        let mut doc = RichDoc::from_plain("one\ntwo");
        let mut state = RichEditorState {
            anchor: 5,
            cursor: 5,
            ..Default::default()
        };
        toggle_block(&mut doc, &mut state, BlockKind::Bullet);
        assert_eq!(doc.blocks[0], BlockKind::Paragraph);
        assert_eq!(doc.blocks[1], BlockKind::Bullet);
    }
}
