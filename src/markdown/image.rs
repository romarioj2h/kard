#[derive(Clone)]
pub(super) enum CachedImage {
    Ready(TextureHandle),
    Error(String),
}

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::process::Command as ProcessCommand;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};

use super::paste::resolve_local_image_path;

// ---------------------------------------------------------------------------

pub(super) fn load_image_cached(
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

pub(super) fn load_image_texture(ctx: &Context, source: &str) -> CachedImage {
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

pub(super) fn load_image_bytes(source: &str) -> Result<Vec<u8>, String> {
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

pub(super) fn decode_base64(input: &str) -> Option<Vec<u8>> {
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
