

# Kard

## Features

create a trello like app with the following features:
- rust with gui
- boards support with lists, cards, backgrounds, and archives per board (sidebar board navigation)
- create lists
    - title
    - color
- create cards
    - title
    - description (Markdown with links and images)
    - color
- move cards between lists
- archive cards (separate archive file with a view to restore or permanently delete)
- delete cards
- delete lists
- edit cards
- edit lists
- keyboard arrows to navigate between cards and lists
- enter to edit cards
- esc should save the card
- context menu for cards 
    - delete
    - edit title
    - edit
    - color selector
- do not show preview of the card in the list view
- remove side panel
- initialize with git
- single click to open card
- double click in list (out of a card) to create a new card, inline just the title
- drag with mouse should scroll through lists
- rename the project to Kard
- collapsible sidebar with board navigation (select, create inline, delete with confirmation modal), collapse/expand, and data actions
- editable board title in the top bar
- Ctrl+ArrowUp / Ctrl+ArrowDown cycles between boards
- per-board solid/gradient background and per-board archive
- state migration from legacy single-board saves and export/import of all boards
- empty "No board selected" state when all boards are deleted
- archive button with count, background picker button, shortcut help button
- board backgrounds (solid presets, custom hex color, gradient presets, remove)
- keyboard help overlay (`?`) listing all shortcuts
- Shift+Enter creates a card inline in the focused list
- Delete archives the focused card
- drag cards to reorder within a list or before a target card in another list
- delete list archives all of its cards
- archive button in the edit-card dialog
- export/import JSON data backup with `~/` path support
- archived cards show archived date and support restore/delete forever
- Malbec-inspired Tailwind-style visual design (dark sidebar, gray canvas, white header/cards, blue accent)
- goat easter egg after clicking the logo 5 times
