# Kard (Rust + egui)

Kard is a small Trello-like vibecoded desktop app built with Rust and `eframe`/`egui`.

## Platform support

**Linux only** (X11 and Wayland). Other platforms are not supported.

## Run

```bash
cargo run
```

Build a release binary:

```bash
cargo build --release --offline
# binary: target/release/kard
```

Run tests:

```bash
cargo test --offline
```

## Features

### Layout & sidebar

- Malbec-inspired interface: dark collapsible sidebar, white top bar, gray canvas,
  rounded gray lists, white/colored cards, and blue primary actions.
- Sidebar **Boards** list: click a board to switch, hover and click `X` to request
  deletion (a confirmation modal shows the board name and warns that its lists,
  cards, and archived cards will be permanently deleted), or use **Create new board**
  for an inline board-name input.
- Board list scrolls when there are many boards; active board is highlighted in blue.
- Sidebar collapses to an icon rail and expands again.
- Sidebar **Data** actions export/import a JSON backup file.
- Click the sidebar logo 5 times for a small goat easter egg.
- Editable board title in the top bar.
- `Ctrl+ArrowUp` / `Ctrl+ArrowDown` cycle to the previous/next board (wrapping).
- Deleting the last board shows a "No board selected" state with a create-board action.

### Boards

- Create, select, rename, and delete boards; each board has its own lists, cards,
  background, and archive view.
- Empty boards show an empty-state illustration and a create-first-list button.
- Existing single-board state and backups migrate automatically into one board.
- Export/import JSON backups contain all boards and the active board selection
  (legacy version-1 exports are also importable).

### Board

- Create, edit, and delete lists (title + color).
- Create, edit, and delete cards (title + Markdown description + color).
- **Add another list** inline at the end of the board; empty boards open a list dialog.
- Card list view shows **titles only**; descriptions are edited in the card popup.
- Single-click a card to open its editor.
- Double-click an empty list area to create a card inline with a title-only input.
- Inline title editing for cards and lists.
- Move cards between lists by dragging, drop a card before another card to reorder,
  or use the card context menu's Move left / Move right.
- Drag the board background to scroll horizontally through lists.
- Dragging a card near the left/right board edge auto-scrolls.
- Per-board background picker: 18 solid presets, custom hex color, 8 gradient presets,
  and remove-background action.
- Context menus:
  - Card: Edit, Edit title, color selector (9 palette swatches), Move left, Move right, Archive, Delete.
  - List title: Edit list, Edit title, Add card, Delete list.
- Deleting a list archives its cards instead of permanently removing them.

### Card editor

- Centered card popup with scrollable body and fixed bottom action buttons.
- Title, Markdown source editor, live rendered preview, and color picker.
- `Ctrl+Enter` saves; `Esc` saves an existing card/list or cancels when creating a new one.
- **Archive** button in the edit-card dialog footer.

### Markdown descriptions

- Markdown source editor with live preview.
- Supports headings (`#`–`######`), bold (`**`), italic (`*`), inline code, fenced code blocks, horizontal rules, quotes, bulleted and numbered lists.
- Clickable links (`[text](url)`): rendered blue/underlined, hand cursor on hover, opens in the browser on click.
- Images (`![alt](source)`): rendered in the preview from:
  - Local paths (`~/...`, `/...`, `file://...`)
  - `data:image/...;base64,...`
  - `http(s)` URLs (downloaded with `curl`)
- Clipboard image paste (`Ctrl+V`) and drag-and-drop image files: pasted bitmaps are saved as files under the persistent app data images directory and inserted as short `~/...` Markdown image paths, avoiding huge base64 text in the editor.

### Archive

- Archive cards from the card context menu, the card editor, or `Delete` on a focused card.
- Header **Archive** button (with count) opens the Archive view.
- Archive view shows the current board's archived cards with title, source list, archived date, color, and rendered Markdown preview, sorted newest first.
- Supports **Restore** (fresh card ID, back to original list; falls back to another/fresh list if the original list was deleted) and **Delete forever**.

### Keyboard shortcuts

- Arrow Left/Right move between lists (preserving/clamping card index).
- Arrow Up/Down move between cards; Up from the first card moves to the list header.
- Enter opens the editor for the focused card/list.
- Shift+Enter creates a card inline in the focused list.
- Delete archives the focused card.
- `?` (Shift + ?) toggles the keyboard shortcut help overlay.
- Ctrl+ArrowUp / Ctrl+ArrowDown switch to the previous/next board.
- Esc saves edits (cancels when creating a new card/list) or closes overlays/modals.
- Ctrl+Enter saves any dialog.

### Data export / import

- **Export data** writes a pretty-printed JSON backup (version 2) containing all
  boards (title, background, lists, cards), active board ID, archive, and `next_id`.
- **Import data** validates and loads version 1 or 2 backups through the same path dialog;
  version-1 single-board backups migrate automatically.
- Paths accept `~/...` expansion and absolute/relative paths.

### Persistence

Data is stored under the platform app data directory, on Linux typically `~/.local/share/kard/` (or `$XDG_DATA_HOME/kard/`):

- `state.json` — boards (title, background, nested lists/cards), active board ID, descriptions, colors, ordering, and `next_id`.
- `archive.json` — archived cards, including source board/list metadata and archived timestamps.
- `images/` — pasted/imported image files referenced from Markdown descriptions.
- `state.json.bak` / `archive.json.bak` — previous valid backups.

Persistence is hardened with:

- Synced temporary-file writes + atomic rename.
- Backup rotation and automatic recovery (and primary repair) from `.bak` if the primary file is corrupt or missing.
- Versioned JSON schema checks, duplicate-ID cleanup, `next_id` repair on load, and automatic migration of legacy single-board state (v1/v2) into a board.
- Automatic save after committed changes and again on exit if dirty.
- Missing or invalid state falls back to the seeded board.

## App icon

The app icon is procedurally embedded in the binary and applied to the window/taskbar. On Linux startup, Kard also writes:

- `~/.local/share/kard/kard.png`
- `~/.local/share/icons/hicolor/256x256/apps/kard.png`
- `~/.local/share/applications/kard.desktop` (matching app id `kard`)

so Wayland/X11 panels and launchers can resolve the running app icon.
