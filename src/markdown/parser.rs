use eframe::egui::{
    self, Color32, Context, FontFamily, FontId, Galley, Pos2, Rect, Stroke, pos2,
    text::{LayoutJob, TextFormat},
};

use super::{LINK_COLOR, MarkdownImage, PreviewLink};
use crate::theme::*;

pub(super) fn extract_markdown_images(text: &str) -> Vec<MarkdownImage> {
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

pub(super) fn parse_bracket_link(
    chars: &[char],
    open_index: usize,
) -> Option<(String, String, usize)> {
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

pub(super) fn split_numbered(s: &str) -> Option<(&str, &str)> {
    let digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && s[digits..].starts_with(". ") {
        Some((&s[..digits + 1], &s[digits + 2..]))
    } else {
        None
    }
}

pub(super) fn append_inline(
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
pub(super) fn flush_inline(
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

pub(super) fn inline_format(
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

pub(super) fn normalize_markdown_url(raw: &str) -> String {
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

pub(super) fn link_url_at_pointer(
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

pub(super) fn open_link_url(ctx: &Context, url: &str) {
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
