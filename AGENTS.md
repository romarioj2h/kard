# AGENTS.md — Kard

Guidance for AI coding agents working in this repository.

## Project overview

**Kard** is a small Trello-like desktop app written in Rust with `eframe` / `egui` (version `0.35.0`). It intentionally has no "boards" concept: the app opens directly onto a horizontal collection of lists containing cards.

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
- `src/model.rs` — `PaletteColor`, list/card/archive/persistence models, focus, dialog/action enums, `normalize_title`.
- `src/app.rs` — `KardApp` state, persistence load/save, seed data, focus lookup, `Drop` save.
- `src/actions.rs` — `UiAction` dispatch, card/list deletion, moving, inline title commits, dialog saves.
- `src/archive.rs` — archive actions and full-window Archive view (`show_archive_modal`, `render_archived_card`) with restore and permanent delete.
- `src/input.rs` — keyboard navigation and editor-opening helpers.
- `src/runtime.rs` — `eframe::App` implementation and global style overrides.
- `src/board.rs`, `src/board_chrome.rs` — board layout, drag-and-drop, header/footer/empty state painting.
- `src/list.rs`, `src/card.rs` — list contents, inline new card, card rendering, context menus, drag ghost.
- `src/dialogs.rs`, `src/dialog_form.rs` — create/edit list and card modals, color picker, title/description form.
- `src/widgets.rs` — pill/coral/soft-add/icon buttons.
- `src/desktop.rs` — Linux desktop entry and icon installation (`kard.png`, `kard.desktop`, hicolor icon copy) so Wayland/X11 panels resolve the app icon by app id `kard`.
- `src/storage.rs` — data paths, atomic writes, JSON load/save with backup recovery.
- `src/tests.rs` — app/action/persistence/archive unit tests.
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

The app follows the warm, calm style of the sibling `todo` app:

- Warm cream canvas `BG` (`#F6F2EC`), white cards (`CARD`), ink text (`INK`), muted/faint secondary text, soft warm borders.
- Coral accent (`ACCENT` `#E8704B`) for primary actions, focus rings, links/icons; forest green `SUCCESS` and other muted palette colors.
- Rounded corners (cards/columns ~16 px, fields/buttons ~10–12 px) and soft shadows (`soft_shadow`).
- Inter fonts everywhere via `theme::regular/medium/semibold/bold`; do not fall back to default egui typography for custom-painted text.
- Header is compact (64 px) with logo mark, overline `KARD · YOUR WORKSPACE`, title, subtitle, and coral `+ New list` pill button.
- No side panel. The board is full-width; columns auto-size between 300–392 px for up to 4 lists and use 320 px for more (horizontal scroll).
- Card list view shows **only card titles** — descriptions are edited in the modal only. Do not reintroduce description previews on the board.
- Toast/tooltips are not used for toolbar buttons; keep hover states static without flicker.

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
  - Card: Edit, Edit title, color selector (9 palette swatches), Move left, Move right, Archive, Delete.
  - List header title: Edit list, Edit title, Add card, Delete list.
- **Dragging**:
  - Dragging a card onto another list moves it (appends to target list).
  - Dragging the board background scrolls horizontally through lists (`ScrollSource`/`DragScroll::Always`).
  - Dragging a card near the left/right board edge auto-scrolls.
- **Lists**: colored top bar/indicator, title, card count badge, pencil/trash icon buttons, pinned `+ Add card` button at bottom, scrollable card area.
- **Cards**: tinted background by color, colored left accent strip, focus coral ring, soft shadow, context menu, hover highlight, drag ghost.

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

- IDs are monotonic `u64` wrappers `ListId` / `CardId`; next ID is `next_id` in `KardApp`.
- Seed data is created in `KardApp::seeded()` (3 lists, 4 cards, including sample Markdown formatting).
- **Persistence**: `src/storage.rs` resolves the app data dir (`$XDG_DATA_HOME/kard` or `~/.local/share/kard` on Linux, `Application Support/kard` on macOS, `%APPDATA%/kard` on Windows). `KardApp` saves lists, cards, descriptions, colors, ordering, and `next_id` as versioned JSON to `state.json`, using a synced temp file + atomic rename, keeping the previous valid state in `state.json.bak`. On load, a corrupt/missing primary recovers from the backup and repairs the primary; otherwise it falls back to `KardApp::seeded()`. Loaded IDs are de-duplicated and `next_id` is repaired if needed. State is saved whenever `KardApp.dirty` is set and again in `Drop` if dirty. Transient UI state (focus, inline edits, open dialogs, editor state) is not persisted.
- Pasted images are stored persistently under `<app data dir>/kard/images/` (not the ephemeral cache) and referenced from Markdown descriptions as `~/...` paths.
- Archived cards are stored separately in `<app data dir>/kard/archive.json` (with `archive.json.bak` backup) via `storage::archive_path()`. Each archived card keeps its title, description, color, and source list metadata; restoring appends it to its original list (or another/fresh list if that list was deleted) with a fresh ID, and permanent delete removes it from the archive file.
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
- Existing tests cover keyboard navigation, Enter-to-edit, inline card creation, moving/deleting/editing actions, card color updates, Markdown image extraction, inline link ranges, image paste detection, base64 handling, Markdown editor preview rendering, persistence round-trips/backup recovery, and archive round-trip/restore.
- When changing model/action logic, add or update unit tests (in `src/tests.rs` or a module's `#[cfg(test)] mod tests`) rather than relying only on manual UI checks.

## Git

- Git repository initialized on branch `main`; `target/` is ignored.
- Commit each coherent change with a concise message.

## Code policies

- Keep files smaller than 400 lines