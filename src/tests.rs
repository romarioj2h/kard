use eframe::egui::{Context, Event, Key, Modifiers, RawInput};
use std::fs;

use crate::app::KardApp;
use crate::markdown::MarkdownEditorState;
use crate::model::*;
use crate::storage;

fn press_with_mod(app: &mut KardApp, key: Key, modifiers: Modifiers) {
    let ctx = Context::default();
    let raw = RawInput {
        events: vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
        ..Default::default()
    };
    ctx.begin_pass(raw);
    app.handle_keyboard(&ctx);
    let _ = ctx.end_pass();
}

fn press(app: &mut KardApp, key: Key) {
    press_with_mod(app, key, Modifiers::NONE);
}

fn card_title(app: &KardApp, id: CardId) -> String {
    app.locate_card(id).map(|(_, c)| c.title.clone()).unwrap()
}

#[test]
fn arrow_keys_navigate_cards_and_lists() {
    let mut app = KardApp::seeded();
    let todo = app.current_lists()[0].id;
    let first_todo = app.current_lists()[0].cards[0].id;
    assert_eq!(
        app.focus,
        Focus {
            list: Some(todo),
            card: Some(first_todo)
        }
    );

    press(&mut app, Key::ArrowRight);
    assert_eq!(
        app.current_lists()[app.list_index(app.focus.list.unwrap()).unwrap()].title,
        "In Progress"
    );
    assert_eq!(
        app.focus.card.map(|id| card_title(&app, id)).as_deref(),
        Some("Build the board UI")
    );

    press(&mut app, Key::ArrowRight);
    assert_eq!(
        app.current_lists()[app.list_index(app.focus.list.unwrap()).unwrap()].title,
        "Done"
    );
    assert_eq!(
        app.focus.card.map(|id| card_title(&app, id)).as_deref(),
        Some("Set up Rust project")
    );

    press(&mut app, Key::ArrowUp);
    assert_eq!(app.focus.card, None);

    press(&mut app, Key::ArrowDown);
    assert!(app.focus.card.is_some());

    press(&mut app, Key::ArrowLeft);
    press(&mut app, Key::ArrowLeft);
    assert_eq!(
        app.current_lists()[app.list_index(app.focus.list.unwrap()).unwrap()].title,
        "To Do"
    );
    assert_eq!(
        app.focus.card.map(|id| card_title(&app, id)).as_deref(),
        Some("Plan project")
    );

    press(&mut app, Key::ArrowDown);
    assert_eq!(
        app.focus.card.map(|id| card_title(&app, id)).as_deref(),
        Some("Buy groceries")
    );
}

#[test]
fn enter_opens_card_editor() {
    let mut app = KardApp::seeded();
    let first = app.current_lists()[0].cards[0].id;
    press(&mut app, Key::Enter);
    match app.dialog {
        Some(Dialog::EditCard { card, .. }) => assert_eq!(card, first),
        _ => panic!("expected edit-card dialog"),
    }
}

#[test]
fn double_click_list_creates_card_inline() {
    let mut app = KardApp::seeded();
    let done = app.current_lists()[2].id;
    let before = app.current_lists()[2].cards.len();

    app.apply_action(UiAction::OpenNewCardInline(done));
    assert!(matches!(
        app.inline_edit,
        Some(InlineEdit::NewCard { list, .. }) if list == done
    ));

    app.apply_action(UiAction::CreateCardInline {
        list: done,
        title: "  Inline card  ".to_string(),
    });
    assert_eq!(app.current_lists()[2].cards.len(), before + 1);
    let new_card = app.current_lists()[2].cards.last().unwrap();
    assert_eq!(new_card.title, "Inline card");
    assert_eq!(new_card.color, PaletteColor::Slate);
    assert_eq!(
        app.focus,
        Focus {
            list: Some(done),
            card: Some(new_card.id)
        }
    );
}

#[test]
fn moving_deleting_and_editing_items() {
    let mut app = KardApp::seeded();
    let todo = app.current_lists()[0].id;
    let doing = app.current_lists()[1].id;
    let card = app.current_lists()[0].cards[1].id;
    let title_before = card_title(&app, card);

    app.apply_action(UiAction::CommitInlineCardTitle {
        card,
        text: "  Renamed card  ".to_string(),
    });
    assert_eq!(card_title(&app, card), "Renamed card");
    assert_ne!(title_before, "Renamed card");

    app.apply_action(UiAction::SetCardColor {
        card,
        color: PaletteColor::Pink,
    });
    assert_eq!(app.locate_card(card).unwrap().1.color, PaletteColor::Pink);

    app.apply_action(UiAction::MoveCardToList {
        card,
        to_list: doing,
    });
    assert_eq!(app.current_lists()[0].cards.len(), 1);
    assert_eq!(app.current_lists()[1].cards.len(), 2);
    assert_eq!(
        app.focus,
        Focus {
            list: Some(doing),
            card: Some(card)
        }
    );

    app.apply_action(UiAction::DeleteCard(card));
    assert_eq!(app.current_lists()[1].cards.len(), 1);
    assert!(app.locate_card(card).is_none());

    app.apply_action(UiAction::DeleteList(todo));
    assert_eq!(app.current_lists().len(), 2);
    assert!(app.list_index(todo).is_none());
}

#[test]
fn state_roundtrips_through_disk() {
    let mut app = KardApp::seeded();
    let list_id = app.current_lists()[0].id;
    let card_id = app.current_lists()[0].cards[0].id;
    let persisted_background = Background::Gradient {
        angle: 135.0,
        stops: vec![
            GradientStop {
                color: "#667eea".to_string(),
                position: 0.0,
            },
            GradientStop {
                color: "#764ba2".to_string(),
                position: 100.0,
            },
        ],
    };
    {
        let board = app.current_board_mut().unwrap();
        board.title = "Persisted workspace".to_string();
        board.background = Some(persisted_background.clone());
    }
    app.apply_action(UiAction::CommitInlineListTitle {
        list: list_id,
        text: "Persisted list".to_string(),
    });
    app.save_dialog(Dialog::EditCard {
        card: card_id,
        title: "Persisted card".to_string(),
        description: "## Saved description\n- item".to_string(),
        editor: MarkdownEditorState::default(),
        color: PaletteColor::Teal,
        focus_title: false,
    });
    assert!(app.dirty);

    let path = std::env::temp_dir().join(format!(
        "kard-state-test-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    app.save_to_path(&path).unwrap();
    let loaded = KardApp::load_from_path(&path).unwrap();
    assert_eq!(loaded.current_lists().len(), app.current_lists().len());
    assert_eq!(loaded.current_board().unwrap().title, "Persisted workspace");
    assert_eq!(
        loaded.current_board().unwrap().background,
        Some(persisted_background)
    );
    assert_eq!(loaded.current_lists()[0].title, "Persisted list");
    let card = loaded.locate_card(card_id).unwrap().1;
    assert_eq!(card.title, "Persisted card");
    assert_eq!(card.description, "## Saved description\n- item");
    assert_eq!(card.color, PaletteColor::Teal);
    assert_eq!(loaded.next_id, app.next_id);

    assert!(KardApp::load_from_path(&path.with_extension("missing")).is_none());
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(storage::backup_path_for(&path));
}

#[test]
fn state_recovers_from_backup_when_primary_is_corrupt() {
    let path = std::env::temp_dir().join(format!(
        "kard-state-backup-test-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut app = KardApp::seeded();
    let list_id = app.current_lists()[0].id;
    app.apply_action(UiAction::CommitInlineListTitle {
        list: list_id,
        text: "First version".to_string(),
    });
    app.save_to_path(&path).unwrap();
    app.apply_action(UiAction::CommitInlineListTitle {
        list: list_id,
        text: "Second version".to_string(),
    });
    app.save_to_path(&path).unwrap();

    fs::write(&path, b"{ definitely not json").unwrap();
    let loaded = KardApp::load_from_path(&path).unwrap();
    assert_eq!(loaded.current_lists()[0].title, "First version");

    let repaired = fs::read_to_string(&path).unwrap();
    assert!(serde_json::from_str::<PersistedState>(&repaired).is_ok());

    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(storage::backup_path_for(&path));
}

#[test]
fn archive_roundtrips_and_restores_cards() {
    let mut app = KardApp::seeded();
    let list_id = app.current_lists()[0].id;
    let card_id = app.current_lists()[0].cards[0].id;
    app.apply_action(UiAction::ArchiveCard(card_id));
    assert!(app.locate_card(card_id).is_none());
    assert_eq!(app.archive.len(), 1);
    assert_eq!(app.archive[0].title, "Plan project");
    assert!(app.dirty && app.archive_dirty);

    let state_path = std::env::temp_dir().join(format!(
        "kard-archive-state-test-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let archive_path = state_path.with_file_name(format!(
        "{}.archive.json",
        state_path.file_stem().unwrap().to_string_lossy()
    ));
    app.save_to_path(&state_path).unwrap();
    app.save_archive_to_path(&archive_path).unwrap();

    let mut loaded = KardApp::load_from_path(&state_path).unwrap();
    loaded.archive = KardApp::load_archive_from_path(&archive_path);
    assert_eq!(loaded.archive.len(), 1);
    assert_eq!(loaded.archive[0].id, card_id);
    assert_eq!(loaded.archive[0].list_id, list_id);
    assert_eq!(loaded.archive[0].description, app.archive[0].description);

    loaded.apply_action(UiAction::RestoreArchivedCard(card_id));
    assert!(loaded.archive.is_empty());
    let restored = loaded.current_lists()[0].cards.last().unwrap();
    assert_eq!(restored.title, "Plan project");
    assert_eq!(loaded.focus.list, Some(list_id));
    assert_eq!(loaded.focus.card, Some(restored.id));

    loaded.apply_action(UiAction::OpenArchive);
    assert!(loaded.archive_open);
    loaded.apply_action(UiAction::CloseArchive);
    assert!(!loaded.archive_open);

    let _ = fs::remove_file(&state_path);
    let _ = fs::remove_file(&archive_path);
    let _ = fs::remove_file(storage::backup_path_for(&state_path));
    let _ = fs::remove_file(storage::backup_path_for(&archive_path));
}
