# Kard (Rust + egui)

Kard is a small Trello-like desktop app built with Rust and `eframe`/`egui`.

## Run

```bash
cargo run
```

## Features

- Create, edit, and delete lists (title + color)
- Create, edit, and delete cards (title + Markdown description + color)
- Markdown descriptions with rendered preview (headings, bold, italic, inline code, code blocks, bullet/numbered lists, quotes)
- Clickable Markdown links and rendered images from local paths, data URIs, URLs, clipboard paste (Ctrl+V), or drag-and-drop
- Single-click a card to open its editor
- Double-click an empty list area to create a card inline by title
- Drag the board background to scroll horizontally through lists (or drag a card near an edge to auto-scroll)
- Move cards between lists by dragging or via the card context menu
- Archive cards from the card context menu and view/restore/delete them in the Archive view
- Card context menu: Edit, Edit title, color selector, Move left/right, Delete
- Card list view shows titles only (descriptions are shown in the editor)
- Full-width board layout with no side panel
- Inline title editing for cards and lists
- Keyboard navigation:
  - Arrow keys: move between lists and cards
  - Enter: edit the focused card (or list)
  - Esc: save edits (cancels when creating a new card/list)
- Dialogs save with Ctrl+Enter or Esc (when editing)
