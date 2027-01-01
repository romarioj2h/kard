# AGENTS.md — Kard

Guidance for AI coding agents working in this repository.

## Project overview

**Kard** is a small Trello-like desktop app written in Rust with `eframe` / `egui` (version `0.35.0`). It supports multiple boards (managed from the collapsible sidebar), each with its own lists, cards, background, and archive view.

Core requirements are tracked in `PROJECT.md`; user-facing docs are in `README.md`.

## Commands

```bash
cargo run                 # launch the app
cargo build --offline     # debug binary at target/debug/kard
cargo test --offline      # run unit tests
cargo build --release --offline   # release binary at target/release/kard
```

- Offline builds work because dependencies are cached. Keep `Cargo.lock` committed.
- After changes, update the app version in `Cargo.toml` accordingly (patch for fixes/docs, minor for features).
- After finishing a task, always rebuild the release binary with `cargo build --release --offline`.
- `eframe 0.35.0` is pinned intentionally: newer `eframe` versions require Rust 1.95+, while this environment uses Rust 1.94.x.
- The package/binary name is `kard` (directory name may still be `trello`).

## Repository layout

- `src/main.rs`
  - Module declarations and `main()` (native window `Kard — Lists & Cards`, app id `kard`, embedded/window app icon).
- `src/model.rs` — `BoardId`/`ListId`/`CardId`, `Board`, `PaletteColor`, list/card/archive/persistence models, focus, dialog/action enums, `normalize_title`.
- `src/app.rs` — `KardApp` state, persistence load/save, legacy v1/v2 single-board migration, seed data, `Drop` save.
- `src/boards.rs` — board accessors (`current_board`, `current_lists`, archive counts), focus normalization, board create/select/delete/switch helpers.
- `src/actions.rs` — `UiAction` dispatch and transient state transitions.
- `src/actions_edit.rs` — card/list deletion (archiving list cards), moving/reordering, inline title commits, dialog saves.
- `src/archive.rs` — archive actions (per-board `board_id`) and centered Archive modal (`show_archive_modal`, `render_archived_card`) with restore and permanent delete.
- `src/input.rs` — keyboard navigation, Ctrl+ArrowUp/Down board switching, help/Delete/Shift+Enter shortcuts, and editor-opening helpers.
- `src/runtime.rs` — `eframe::App` implementation, sidebar/header/board panel layout, overlay orchestration, global style overrides.
- `src/sidebar.rs`, `src/sidebar_boards.rs` — collapsible dark sidebar with boards navigation, inline board creation, logo easter-egg click counter, and data actions.
- `src/board.rs`, `src/board_chrome.rs` — board layout/background painting, drag-and-drop targets/reordering, top header, empty/no-board state painting.
- `src/add_list.rs` — inline "Add another list" block.
- `src/list.rs`, `src/card.rs` — list contents, inline new card, card rendering, context menus, drag ghost.
- `src/background.rs`, `src/background_picker.rs` — solid/gradient background parsing, gradient mesh painting, and top-right background picker.
- `src/data.rs` — versioned JSON export/import bundle (all boards; legacy v1 import), data dialog, date helpers.
- `src/overlays.rs` — keyboard shortcuts help modal and goat easter egg modal.
- `src/dialogs.rs`, `src/dialog_form.rs` — centered create/edit list and card modals, color picker, title/description form.
- `src/widgets.rs` — pill/primary/soft/danger/toolbar/icon buttons and icon drawing dispatch.
- `src/desktop.rs` — Linux desktop entry and icon installation (`kard.png`, `kard.desktop`, hicolor icon copy) so Wayland/X11 panels resolve the app icon by app id `kard`.
- `src/storage.rs` — data paths, `~/` path expansion, atomic writes, JSON load/save with backup recovery.
- `src/tests.rs`, `src/tests_features.rs` — app/action/persistence/archive/malbec-feature unit tests.
- `src/markdown.rs` + `src/markdown/{render,parser,paste,image}.rs`
  - Markdown card description editor (`MarkdownEditorState`) with source `TextEdit` and rendered preview.
  - Markdown renderer (headings, bold/italic/code, lists, quotes, code blocks, clickable links, rendered images).
  - Clipboard image paste/drop support (`arboard`, PNG data URIs), image texture cache/loading.
  - Tests for Markdown parsing, image paste detection, and preview rendering.
- `src/theme.rs` + `src/theme/{icons,icon_image}.rs`
  - Design palette constants, embedded Inter font installer, global light theme style.
  - Hand-painted icon helpers (`paint_check`, `paint_plus`, `paint_pencil`, `paint_trash`, etc.) and procedural app icon (`app_icon()` for the window and `app_icon_png()` for Linux desktop integration).
  - Adapted from the sibling `/home/romario/Projects/todo` project; some helpers are unused and covered by `#![allow(dead_code)]`.
- `assets/fonts/`
  - Embedded Inter font weights (`Regular`, `Medium`, `SemiBold`, `Bold`) and their license.
- `PROJECT.md` — feature list (keep completed TODO items moved into Features).
- `README.md` — run instructions and feature summary.

## Visual design language

The app follows the Malbec-inspired Tailwind-style look (ported from `/home/romario/Projects/malbec`):

- Dark gray sidebar `SIDEBAR` (`#1F2937`), gray-50 canvas `BG` (`#F9FAFB`), white header/cards (`CARD`), ink text `INK` (`#1F2937`), muted/faint secondary text, gray borders.
- Blue accent (`ACCENT` `#2563EB`) for primary actions, focus rings, active sidebar item, links/icons; Tailwind-style card colors (red/orange/yellow/green/teal/blue/purple/pink soft backgrounds with 400-shade accents; Slate is "None"/white).
- Rounded corners (cards/lists/buttons ~8 px, modals ~12 px) and soft shadows (`soft_shadow`).
- Inter fonts everywhere via `theme::regular/medium/semibold/bold`; do not fall back to default egui typography for custom-painted text.
- Collapsible left sidebar (`64 px` collapsed / `256 px` expanded) with logo, `BOARDS` navigation (select, hover-delete `X`, inline `Create new board`), and bottom `DATA` export/import actions.
- Top header (white, ~56 px) with editable board title on the left and `Archive` (current board count), `Background`, and `Shortcuts` toolbar buttons on the right. Hidden when no board is selected; the main area shows a "No board selected" state.
- Board area below header uses the selected solid/gradient background or gray-50; lists are gray-100 columns (~288 px wide) with a colored list dot/title, X/pencil icons, scrollable cards, and flat `Add a card` button; `Add another list` block sits at the end.
- Card list view shows **only card titles** — descriptions are edited in the modal only. Do not reintroduce description previews on the board.
- Card edit/archive/help/data dialogs are centered white modals with subtle borders/shadows; the Markdown editor remains the description editor.
- Performance guidelines: keep hover states static (avoid `animate_bool_*` repaint loops), avoid shadows on cards/lists (use borders/focus strokes), keep scroll-area edge fades disabled (`style.spacing.scroll.fade.strength = 0.0` — fades paint light bars over custom board backgrounds), and call `ctx.request_repaint()` only when state changed or an overlay opened/closed so visual updates appear on the next frame without spinning idle.

## Interaction behavior (must preserve)

- **Single click a card** → opens the Edit Card dialog.
- **Double click an empty area in a list** (outside cards) → creates a new card inline with a title-only input. Enter/blur commits, Esc cancels, empty title cancels.
- **Inline new list**: `Add another list` block at the board end opens a title input; Enter/blur commits, Esc cancels. New lists default to blue and can be recolored via Edit list.
- **Esc semantics**:
  - Editing existing card/list (modal or inline title): Esc **saves**.
  - Creating a new card/list or inline draft: Esc **cancels**.
  - Ctrl+Enter saves any dialog; clicking outside modal cancels.
  - Esc or backdrop click closes archive/help/background/data/easter-egg overlays.
- **Keyboard navigation**:
  - Arrow Left/Right move between lists (preserving/clamping card index).
  - Arrow Up/Down move between cards; Up from the first card moves to the list header.
  - Enter opens editor for focused card/list.
  - Shift+Enter creates a new inline card in the focused list.
  - Delete archives the focused card.
  - `?` (Shift + ?) toggles the keyboard shortcuts help modal.
  - Ctrl+ArrowUp / Ctrl+ArrowDown switch to the previous/next board (wrapping).
- **Context menus**:
  - Card: Edit, Edit title, color selector (9 palette swatches), Move left, Move right, Archive, Delete.
  - List header title: Edit list, Edit title, Add card, Delete list.
- **Dragging**:
  - Dragging a card onto another list appends it; dropping onto a card inserts before that card (reorders within a list and across lists).
  - Dragging the board background scrolls horizontally through lists (`ScrollSource`/`DragScroll::Always`).
  - Dragging a card near the left/right board edge auto-scrolls.
- **Lists**: colored dot, title, pencil/X icon buttons, scrollable card area, flat `Add a card` button; deleting a list archives all its cards.
- **Cards**: white or colored background, focus blue ring, soft shadow, context menu, hover highlight, drag ghost.
- **Sidebar**: dark collapsible rail; `BOARDS` items select boards and show a hover `X` delete button that opens a confirmation modal (board name + permanent-delete warning; Cancel/Esc/backdrop closes, Delete board confirms); `Create new board` opens an inline input (Enter/blur creates, Esc cancels; empty title cancels); collapsed rail shows initial letters and expands on create; bottom Data section opens export/import path dialogs; logo click 5 times opens goat easter egg.
- **Boards**: each board owns its lists/cards, background, title, and archive view; `UiAction::RequestDeleteBoard` opens the confirm modal and only `UiAction::DeleteBoard` performs deletion; deleting a board removes its lists/cards and archived cards; deleting the last board leaves no active board and shows the no-board state; creating a board selects it.
- **Header**: editable board title, Archive (current board count), Background picker for the current board (solid presets/custom hex/gradient presets/remove), Shortcuts help button.
- **Card editor**: centered modal with Markdown source + preview, color picker, and an Archive button in edit mode.

## Markdown editor

Implemented without external Markdown/editor crates in `src/markdown.rs` and `src/markdown/`.

- Card descriptions are stored as Markdown `String`s.
- `markdown_editor` renders a multiline Markdown source `TextEdit` (explicit id `card_description_markdown`) with a live rendered preview below when non-empty.
- Markdown preview supports headings (`#`–`######`), bold (`**`), italic (`*`), inline code, fenced code blocks, horizontal rules, quotes, bullet/numbered lists, links (`[text](url)`), and images (`![alt](source)`).
- Links in the preview are blue/underlined, show a hand cursor on hover, and open in the browser when clicked.
- Images in the preview support local paths (`~/...`, `/...`, `file://...`), `data:image/...;base64,...`, and `http(s)` URLs (downloaded via `curl`). Decoded with the `image` crate (`png`, `jpeg`, `bmp` features) and cached as `TextureHandle`s in `MarkdownEditorState`.
- Image paste/drop: `KardApp::raw_input_hook` calls `markdown::handle_paste_input`, which consumes clipboard images via `arboard`, clipboard file lists, image paths/`file://` URIs/data URIs in clipboard text, and dropped image files. Clipboard bitmaps (and data URIs) are saved as PNG/image files under the persistent app data images dir (`~/.local/share/kard/images/` by default, via `storage::images_dir()`) and inserted as short `~/...` Markdown image paths so the editor does not get flooded with base64 text. It also handles image-only Ctrl/Cmd+V (where egui-winit emits no `Event::Paste`) by watching the V key-release while the description editor is focused. Pending image markdown is inserted at the TextEdit cursor/selection as `![alt](source)`.
- Editor hint label: "Markdown  ·  Ctrl+V pastes images". No rich text toolbar or custom canvas editor is used.

## Data model / state notes

- IDs are monotonic `u64` wrappers `BoardId` / `ListId` / `CardId` sharing `next_id`; active board is `current_board_id: Option<BoardId>`. `KardApp::current_board()` / `current_lists()` scope list/card operations to the active board.
- Seed data is created in `KardApp::seeded()` (one "My Board" board with 3 lists and 4 cards, including sample Markdown formatting).
- **Persistence**: `src/storage.rs` resolves the app data dir (`$XDG_DATA_HOME/kard` or `~/.local/share/kard` on Linux, `Application Support/kard` on macOS, `%APPDATA%/kard` on Windows). `KardApp` saves boards (title, background, nested lists/cards), active board ID, descriptions, colors, ordering, and `next_id` as versioned JSON (state version 3; v1/v2 flat states migrate into a single board) to `state.json`, using a synced temp file + atomic rename, keeping the previous valid state in `state.json.bak`. On load, a corrupt/missing primary recovers from the backup and repairs the primary; otherwise it falls back to `KardApp::seeded()`. Loaded IDs are de-duplicated and `next_id` is repaired if needed. State is saved whenever `KardApp.dirty` is set and again in `Drop` if dirty. Transient UI state (focus, inline edits, creating board draft, open dialogs, sidebar collapsed, picker tab, editor state) is not persisted.
- **Archive**: stored separately in `archive.json` (version 3 adds `board_id`; v1/v2 load with `board_id: None`, assigned to the first board on startup). Archived cards keep source board/list metadata, the archive view filters to the current board, and restoring targets the original board/list (or falls back to current/first board, fresh list/board if needed) with a fresh ID.
- **Export/import**: `src/data.rs` defines an `ExportBundle` JSON (version 2: `exported_at` + `data` with boards, current_board_id, next_id, archived_cards; legacy v1 flat single-board exports are still importable), written via `storage::atomic_write`; import validates version, migrates v1, and repairs duplicate/zero IDs and archive board references. Paths support `~/` expansion.
- Pasted images are stored persistently under `<app data dir>/kard/images/` (not the ephemeral cache) and referenced from Markdown descriptions as `~/...` paths.
- Archived cards are stored separately in `<app data dir>/kard/archive.json` (with `archive.json.bak` backup) via `storage::archive_path()`. Each archived card keeps its title, description, color, source board/list metadata; restoring appends it to its original list (or another/fresh list/board if deleted) with a fresh ID, and permanent delete removes it from the archive file.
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
- Existing tests cover keyboard navigation, Enter-to-edit, inline card creation, moving/deleting/editing actions, card color updates, Markdown image extraction, inline link ranges, image paste detection, base64 handling, Markdown editor preview rendering, persistence round-trips/backup recovery, archive round-trip/restore, Shift+Enter/Delete/?/Ctrl+Arrow shortcuts, drag-before reordering, list-delete archiving, board create/select/switch/delete and per-board archives/backgrounds, legacy state/export migration, multi-board state round-trip, export/import round-trip and validation, background hex parsing/date formatting.
- When changing model/action logic, add or update unit tests (in `src/tests.rs` or a module's `#[cfg(test)] mod tests`) rather than relying only on manual UI checks.

## Git

- Git repository initialized on branch `main`; `target/` is ignored.
- Commit each coherent change with a concise message.

## Code policies

- Keep files smaller than 400 lines