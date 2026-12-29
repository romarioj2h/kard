//! A small rich-text description model and inline editor.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontFamily, FontId, Frame, Id, Margin, Rect, Sense, Stroke,
    StrokeKind, TextEdit, Ui, Vec2, pos2,
    text::{CCursor, CCursorRange, Galley, LayoutJob, TextFormat},
    widgets::text_edit::TextEditOutput,
};

use crate::theme::*;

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

#[derive(Clone, Debug, Default)]
pub struct RichDoc {
    pub text: String,
    pub styles: Vec<StyleRange>,
    pub blocks: Vec<BlockKind>,
}

#[derive(Clone, Default)]
pub struct RichEditorState {
    selection: Option<(usize, usize)>,
    active_line: usize,
    focus_editor: bool,
    pending_style: Option<InlineStyle>,
    pending_pos: Option<usize>,
}

impl RichDoc {
    pub fn from_plain(text: impl Into<String>) -> Self {
        let text = text.into();
        let line_count = line_count(&text);
        Self {
            text,
            styles: Vec::new(),
            blocks: vec![BlockKind::Paragraph; line_count],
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

        if used_pending {
            state.pending_style = None;
            state.pending_pos = None;
        }
        let _ = delete_len;
    }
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
    let (start, end) = state.selection.unwrap_or((0, 0));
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
    let (start, end) = state.selection.unwrap_or((0, 0));
    let (start, end) = (start.min(text_len), end.min(text_len));
    if end > start {
        let active = (start..end).all(|i| style_at(&doc.styles, i).get(attr));
        apply_style_range(&mut doc.styles, start, end, attr, !active);
        state.focus_editor = true;
        return;
    }
    let cursor = start;
    if let Some((ws, we)) = word_range_at(&doc.text, cursor) {
        let active = (ws..we).all(|i| style_at(&doc.styles, i).get(attr));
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
    let cursor = state.selection.map(|(s, _)| s.min(text_len)).unwrap_or(0);
    let line = line_index_at_char(&doc.text, cursor);
    doc.blocks
        .get(line)
        .copied()
        .unwrap_or(BlockKind::Paragraph)
}

fn toggle_block(doc: &mut RichDoc, state: &mut RichEditorState, kind: BlockKind) {
    doc.ensure_blocks();
    let text_len = doc.text.chars().count();
    let (start, end) = state.selection.unwrap_or((0, 0));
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
                    "Bold",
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
                    "Italic",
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
                    "Inline code",
                    "code",
                ) {
                    toggle_inline(doc, state, InlineAttr::Code);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_h1"),
                    "H1",
                    34.0,
                    active_block == BlockKind::Heading1,
                    "Heading 1",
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
                    "Heading 2",
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Heading2);
                }
                if format_button(
                    ui,
                    ui.make_persistent_id("rt_bullet"),
                    "• List",
                    58.0,
                    active_block == BlockKind::Bullet,
                    "Bulleted list",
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
                    "Numbered list",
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
                    "Quote",
                    "plain",
                ) {
                    toggle_block(doc, state, BlockKind::Quote);
                }
            });
        });

    ui.add_space(8.0);

    let old_text = doc.text.clone();
    let styles_snapshot = doc.styles.clone();
    let blocks_snapshot = doc.blocks.clone();
    let mut layouter = move |ui: &Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
        build_rich_galley(
            ui,
            buf.as_str(),
            &styles_snapshot,
            &blocks_snapshot,
            wrap_width,
        )
    };

    let editor_id = ui.make_persistent_id("rich_description_editor");
    let frame = Frame::new()
        .fill(Color32::from_rgb(0xFB, 0xF9, 0xF6))
        .stroke(Stroke::new(1.0, BORDER_STRONG))
        .corner_radius(12)
        .inner_margin(Margin {
            left: 32,
            right: 12,
            top: 10,
            bottom: 10,
        });

    let refocusing = state.focus_editor;
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        TextEdit::multiline(&mut doc.text)
            .id(editor_id)
            .frame(Frame::NONE)
            .hint_text("Write a description…")
            .desired_width(f32::INFINITY)
            .desired_rows(7)
            .margin(Margin::ZERO)
            .layouter(&mut layouter)
            .show(ui)
    });

    let frame_rect = inner.response.rect;
    let output = inner.inner;

    let changed = doc.text != old_text;
    if changed {
        doc.handle_text_change(&old_text, state);
    }

    if state.focus_editor {
        output.response.request_focus();
        if let Some((start, end)) = state.selection {
            let char_len = doc.text.chars().count();
            let start = start.min(char_len);
            let end = end.min(char_len);
            let mut restored = output.state.clone();
            restored.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(start),
                CCursor::new(end),
            )));
            restored.store(ui.ctx(), output.response.id);
        }
        state.focus_editor = false;
    }

    let prev_selection = state.selection;
    if let Some(cursor_range) = output.cursor_range {
        let range = cursor_range.as_sorted_char_range();
        let char_len = doc.text.chars().count();
        let start = range.start.0.min(char_len);
        let end = range.end.0.min(char_len);
        let next = (start, end);
        if !changed && prev_selection != Some(next) {
            state.pending_style = None;
            state.pending_pos = None;
        }
        state.selection = Some(next);
        state.active_line = line_index_at_char(&doc.text, start);
    } else if refocusing {
        // Keep the stored selection while focus is restored to the editor.
        state.focus_editor = false;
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

    paint_gutter(ui, &doc.blocks, &output, frame_rect);
}

fn format_button(
    ui: &mut Ui,
    id: Id,
    label: &str,
    width: f32,
    active: bool,
    tooltip: &str,
    style: &str,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.1);
    let painter = ui.painter_at(rect);
    let fill = if active {
        ACCENT_SOFT
    } else if hover > 0.0 {
        mix(CARD, FIELD_SOFT, hover)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if active {
        Stroke::new(1.0, alpha(ACCENT, 110))
    } else {
        Stroke::NONE
    };
    painter.rect(rect, 7.0, fill, stroke, StrokeKind::Inside);
    let color = if active {
        ACCENT_TEXT
    } else {
        mix(MUTED, INK, hover)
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
    response.clicked()
}

fn build_rich_galley(
    ui: &Ui,
    text: &str,
    styles: &[StyleRange],
    blocks: &[BlockKind],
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
        let format = rich_text_format(kind, inline);
        let slice = &text[byte_offsets[start]..byte_offsets[end]];
        job.append(slice, 0.0, format);
    }

    ui.fonts_mut(|f| f.layout_job(job))
}

fn rich_text_format(kind: BlockKind, inline: InlineStyle) -> TextFormat {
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
    let color = if inline.code {
        WARNING_TEXT
    } else if matches!(kind, BlockKind::Quote) {
        mix(INK, MUTED, 0.35)
    } else {
        INK
    };
    let background = if inline.code {
        FIELD_SOFT
    } else {
        Color32::TRANSPARENT
    };
    TextFormat {
        font_id,
        color,
        background,
        italics: inline.italic || matches!(kind, BlockKind::Quote),
        ..Default::default()
    }
}

fn paint_gutter(ui: &Ui, blocks: &[BlockKind], output: &TextEditOutput, frame_rect: Rect) {
    let painter = ui.painter_at(frame_rect);
    let mut line_idx = 0usize;
    let mut painted_line = usize::MAX;

    for placed in &output.galley.rows {
        if painted_line != line_idx {
            let kind = blocks
                .get(line_idx)
                .copied()
                .unwrap_or(BlockKind::Paragraph);
            let center_y = output.galley_pos.y + placed.pos.y + placed.row.size.y * 0.5;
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
                    let y0 = output.galley_pos.y + placed.pos.y + 2.0;
                    let bar = Rect::from_min_size(
                        pos2(frame_rect.left() + 10.0, y0),
                        Vec2::new(3.0, (placed.row.size.y - 4.0).max(8.0)),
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
            selection: Some((0, 5)),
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
    fn block_toggle_applies_to_active_line() {
        let mut doc = RichDoc::from_plain("one\ntwo");
        let mut state = RichEditorState {
            selection: Some((5, 5)),
            ..Default::default()
        };
        toggle_block(&mut doc, &mut state, BlockKind::Bullet);
        assert_eq!(doc.blocks[0], BlockKind::Paragraph);
        assert_eq!(doc.blocks[1], BlockKind::Bullet);
    }
}
