use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use eframe::egui::{self, Context, Event, Id, Key};
use image::ImageEncoder as _;

use super::DESCRIPTION_EDITOR_ID;
use super::MarkdownEditorState;
use super::image::decode_base64;
use crate::storage;

// ---------------------------------------------------------------------------
// Paste and clipboard handling
// ---------------------------------------------------------------------------

/// Handles markdown image paste and image file drops before egui processes raw input.
pub(crate) fn handle_paste_input(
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

pub(super) fn queue_image(state: &mut MarkdownEditorState, alt: &str, source: &str) {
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

pub(super) fn escape_alt(alt: &str) -> String {
    alt.replace(']', "\\]")
}

pub(super) fn clipboard_image_source() -> Result<Option<String>, String> {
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

pub(super) fn encode_clipboard_image_png(image: arboard::ImageData<'_>) -> Result<Vec<u8>, String> {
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

pub(super) fn materialize_data_uri(source: &str) -> Option<String> {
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

pub(super) fn persist_image_bytes(bytes: &[u8], extension: &str) -> Result<String, String> {
    let path = store_image_bytes_in_dir(&storage::images_dir(), bytes, extension)?;
    Ok(shorten_home_path(&path))
}

pub(super) fn store_image_bytes_in_dir(
    dir: &Path,
    bytes: &[u8],
    extension: &str,
) -> Result<PathBuf, String> {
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

pub(super) fn shorten_home_path(path: &Path) -> String {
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

pub(super) fn image_source_from_text(text: &str) -> Option<String> {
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

pub(super) fn is_supported_image_path(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "bmp")
    )
}

pub(super) fn resolve_local_image_path(src: &str) -> String {
    let src = src.trim();
    if let Some(rest) = src.strip_prefix("file://") {
        return decode_percent(rest);
    }
    if let Some(rest) = src.strip_prefix("~/") {
        return format!("{}/{}", std::env::var("HOME").unwrap_or_default(), rest);
    }
    src.to_owned()
}

pub(super) fn decode_percent(input: &str) -> String {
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

pub(super) fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub(super) fn encode_base64(input: &[u8]) -> String {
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
