# AGENTS.md — Kard

Guidance for AI coding agents working in this repository.

## Project overview

**Kard** is a small Trello-like desktop app written in Rust with `eframe` / `egui` (version `0.35.0`). It intentionally has no "boards" concept: the app opens directly onto a horizontal collection of lists containing cards.

Core requirements are tracked in `PROJECT.md`; user-facing docs are in `README.md`.

## Commands

```bash
cargo run                 # launch the app
cargo build --offline     # debug binary at target/debug/kard
cargo test --offline      # run unit tests (8 currently)
cargo build --release --offline   # release binary at target/release/kard
```

- Offline builds work because dependencies are cached. Keep `Cargo.lock` committed.
- `eframe 0.35.0` is pinned intentionally: newer `eframe` versions require Rust 1.95+, while this environment uses Rust 1.94.x.
- The package/binary name is `kard` (directory name may still be `trello`).

## Repository layout

- `src/main.rs`
  - App state (`KardApp`), lists/cards/focus/actions, and all board/header/footer/list/card rendering.
  - List/card creation, editing, deletion, moving, drag-and-drop, keyboard shortcuts, context menus, inline title editing, and inline new-card creation.
  - Modal dialogs for creating/editing lists and cards, color picker, and card title/description form.
  - `main()` creates the native window (`Kard — Lists & Cards`, app id `kard`, embedded app icon).
- `src/rich_text.rs`
  - Rich text description model (`RichDoc`, `StyleRange`, `LinkRange`, `RichImage`, `BlockKind`, `InlineStyle`).
  - Rich editor state (`RichEditorState`) and toolbar/editor rendering.
  - Inline links editor, image panel/gallery, image texture cache/loading.
  - Tests for rich text model behavior.
- `src/theme.rs`
  - Design palette constants, embedded Inter font installer, global light theme style.
  - Hand-painted icon helpers (`paint_check`, `paint_plus`, `paint_pencil`, `paint_trash`, etc.) and procedural app icon.
  - Adapted from the sibling `/home/romario/Projects/todo` project; some helpers are unused and covered by `#![allow(dead_code)]`.
- `assets/fonts/`
  - Embedded Inter font weights (`Regular`, `Medium`, `SemiBold`, `Bold`) and their license.
- `PROJECT.md` — feature list (keep completed TODO items moved into Features).
- `README.md` — run instructions and feature summary.

## Visual design language

The app follows the warm, calm style of the sibling `todo` app:

- Warm cream canvas `BG` (`#F6F2EC`), white cards (`CARD`), ink text (`INK`), muted/faint secondary text, soft warm borders.
- Coral accent (`ACCENT` `#E8704B`) for primary actions, focus rings, links/icons; forest green `SUCCESS` and other muted palette colors.
- Rounded corners (cards/columns ~16 px, fields/buttons ~10–12 px) and soft shadows (`soft_shadow`).
- Inter fonts everywhere via `theme::regular/medium/semibold/bold`; do not fall back to default egui typography for custom-painted text.
- Header is compact (64 px) with logo mark, overline `KARD · YOUR WORKSPACE`, title, subtitle, and coral `+ New list` pill button.
- No side panel. The board is full-width; columns auto-size between 300–392 px for up to 4 lists and use 320 px for more (horizontal scroll).
- Card list view shows **only card titles** — descriptions are edited in the modal only. Do not reintroduce description previews on the board.
- Toast/tooltips are not used for toolbar buttons; rich editor toolbar hover must remain a static, non-animated fill/border change (no flicker).

## Interaction behavior (must preserve)

- **Single click a card** → opens the Edit Card dialog.
- **Double click an empty area in a list** (outside cards) → creates a new card inline with a title-only input. Enter/blur commits, Esc cancels, empty title cancels.
- **Esc semantics**:
  - Editing existing card/list (modal or inline title): Esc **saves**.
  - Creating a new card/list or inline draft: Esc **cancels**.
  - Ctrl+Enter saves any dialog; clicking outside modal cancels.
- **Keyboard navigation**:
  - Arrow Left/Right move between lists (preserving/clamping card index).
  - Arrow Up/Down move between cards; Up from the first card moves to the list header.
  - Enter opens editor for focused card/list.
- **Context menus**:
  - Card: Edit, Edit title, color selector (9 palette swatches), Move left, Move right, Delete.
  - List header title: Edit list, Edit title, Add card, Delete list.
- **Dragging**:
  - Dragging a card onto another list moves it (appends to target list).
  - Dragging the board background scrolls horizontally through lists (`ScrollSource`/`DragScroll::Always`).
  - Dragging a card near the left/right board edge auto-scrolls.
- **Lists**: colored top bar/indicator, title, card count badge, pencil/trash icon buttons, pinned `+ Add card` button at bottom, scrollable card area.
- **Cards**: tinted background by color, colored left accent strip, focus coral ring, soft shadow, context menu, hover highlight, drag ghost.

## Rich text editor

Implemented without external editor crates in `src/rich_text.rs`:

- `RichDoc` stores arbitrary plain `text`, inline style ranges (`bold`, `italic`, `code`), block kinds per line (`Paragraph`, `Heading1`, `Heading2`, `Bullet`, `Numbered`, `Quote`), inline link ranges, and attached images.
- The description editor is a custom canvas widget (not `TextEdit`): every frame it builds a `LayoutJob`/`Galley` directly from `RichDoc`, paints selection, caret, placeholder, and gutter markers (bullets/numbers/quotes), and handles input itself. Keyboard support includes typing, Enter/Backspace/Delete, arrows, Home/End, Shift selection, Ctrl/Cmd word movement, Ctrl/Cmd+A, copy/cut/paste, and undo/redo (Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z or Ctrl/Cmd+Y). Mouse supports click placement, drag selection, and double-click word selection.
- Toolbar buttons: Bold, Italic, inline code, H1, H2, Bulleted list, Numbered list, Quote, Link, Image. Active states reflect current selection/line.
- Inline style toggles operate on selected text; with a collapsed cursor they toggle the current word, or set a pending style for the next inserted characters.
- Text edits update style ranges, block kinds (newlines split/merge lines), and link ranges through a character-level prefix/suffix diff in `RichDoc::handle_text_change`.
- Links: inline panel with text + URL; supports apply/edit/remove, auto-prefixes `https://` when no scheme, renders blue underlined in the editor, follows text edits, and opens in the browser when clicked (hand cursor on hover). Pressing Enter at the end of a link ends the link on the new line.
- Images: inline panel with source + optional alt text; supported sources: local paths (`~/...`, `/...`, `file://...`), `data:image/...;base64,...`, and `http(s)` URLs (downloaded via `curl`). Decoded with the `image` crate (`png`, `jpeg`, `bmp` features) and cached as `TextureHandle`s in `RichEditorState`. Preview gallery below the editor with Remove buttons.
- Image paste/drop: `KardApp::raw_input_hook` calls `rich_text::handle_paste_input`, which consumes clipboard images via `arboard` (stored as PNG data URIs), image paths/`file://` URIs/data URIs in clipboard text, clipboard file lists, and dropped image files. It also handles image-only Ctrl/Cmd+V (where egui-winit emits no `Event::Paste`) by watching the V key-release while the editor is focused. The Image panel also has a `Paste clipboard` button.
- Dialog hint copy: "Select text and use the toolbar to format it  ·  Ctrl+V pastes images". No Markdown syntax/UI remains.

## Data model / state notes

- IDs are monotonic `u64` wrappers `ListId` / `CardId`; next ID is `next_id` in `KardApp`.
- Seed data is created in `KardApp::seeded()` (3 lists, 4 cards, including sample rich text formatting).
- **No persistence**: state is in-memory only; restarting resets to seed data. Do not assume serialization exists.
- Actions flow through `UiAction` collected during immediate-mode rendering, applied after rendering via `KardApp::apply_action` (keeps borrows simple). Follow this pattern when adding interactions.
- Text input uses explicit `Id`s via `ui.make_persistent_id(...)`.

## egui 0.35 gotchas

- `eframe::App` trait uses `fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame)` (not `update`).
- Panels are shown inside the root `Ui`: `egui::Panel::top/bottom/left(...).show(ui, ...)`, `CentralPanel::default().show(ui, ...)`; add `CentralPanel` last. `Modal` still takes `&Context`.
- `TextEdit::frame` takes `egui::Frame` (use `Frame::NONE`), not a `bool`.
- `App::ui` root has no background/margin; wrap content in panels with explicit `Frame`.
- `ScrollArea` drag scrolling requires `ScrollSource { drag: DragScroll::Always, .. }`.
- Custom painting uses `ui.painter_at(rect)` and `painter.galley`/`painter.text` with theme fonts; use `Animate`-free static hover in toolbar buttons.
- `egui::TextEditOutput` lives at `egui::widgets::text_edit::TextEditOutput`; `SizedTexture` at `egui::load::SizedTexture`; `Galley` at `egui::text::Galley`.

## Testing conventions

- Run `cargo test --offline` before committing.
- Existing tests cover keyboard navigation, Enter-to-edit, inline card creation, moving/deleting/editing actions, card color updates, rich text style/block/link edits, text insertion/deletion, undo/redo, boundary helpers, image paste detection, and editor rendering.
- When changing model/action logic, add or update unit tests in the same file (`#[cfg(test)] mod tests`) rather than relying only on manual UI checks.

## Git

- Git repository initialized on branch `main`; `target/` is ignored.
- Commit each coherent change with a concise message.
