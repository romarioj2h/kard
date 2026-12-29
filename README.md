# Kard (Rust + egui)

Kard is a small Trello-like desktop app built with Rust and `eframe`/`egui`.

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

### Board

- Create, edit, and delete lists (title + color).
- Create, edit, and delete cards (title + Markdown description + color).
- Full-width board layout with no side panel.
- Card list view shows **titles only**; descriptions are edited in the card popup.
- Single-click a card to open its editor.
- Double-click an empty list area to create a card inline with a title-only input.
- Inline title editing for cards and lists.
- Move cards between lists by dragging, or via the card context menu.
- Drag the board background to scroll horizontally through lists.
- Dragging a card near the left/right board edge auto-scrolls.
- Context menus:
  - Card: Edit, Edit title, color selector (9 palette swatches), Move left, Move right, Archive, Delete.
  - List title: Edit list, Edit title, Add card, Delete list.

### Card editor

- Full-window card popup with scrollable content and fixed bottom action buttons.
- Title, Markdown source editor, live rendered preview, and color picker.
- `Ctrl+Enter` saves; `Esc` saves an existing card/list or cancels when creating a new one.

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

- Archive cards from the card context menu instead of deleting them.
- Header **Archive** button (with count) opens the Archive view.
- Archive view shows archived cards with title, source list, color, and rendered Markdown preview.
- Supports **Restore** (fresh card ID, back to original list; falls back to another/fresh list if the original list was deleted) and **Delete forever**.

### Keyboard navigation

- Arrow Left/Right move between lists (preserving/clamping card index).
- Arrow Up/Down move between cards; Up from the first card moves to the list header.
- Enter opens the editor for the focused card/list.
- Esc saves edits (cancels when creating a new card/list).

### Persistence

Data is stored under the platform app data directory, on Linux typically `~/.local/share/kard/` (or `$XDG_DATA_HOME/kard/`):

- `state.json` — lists, cards, descriptions, colors, ordering, and `next_id`.
- `archive.json` — archived cards, including source list metadata.
- `images/` — pasted/imported image files referenced from Markdown descriptions.
- `state.json.bak` / `archive.json.bak` — previous valid backups.

Persistence is hardened with:

- Synced temporary-file writes + atomic rename.
- Backup rotation and automatic recovery (and primary repair) from `.bak` if the primary file is corrupt or missing.
- Versioned JSON schema checks, duplicate-ID cleanup, and `next_id` repair on load.
- Automatic save after committed changes and again on exit if dirty.
- Missing or invalid state falls back to the seeded board.

## App icon

The app icon is procedurally embedded in the binary and applied to the window/taskbar. On Linux startup, Kard also writes:

- `~/.local/share/kard/kard.png`
- `~/.local/share/icons/hicolor/256x256/apps/kard.png`
- `~/.local/share/applications/kard.desktop` (matching app id `kard`)

so Wayland/X11 panels and launchers can resolve the running app icon.
