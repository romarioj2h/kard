use eframe::egui::{Context, Event, Key, Modifiers, RawInput};
use std::fs;

use crate::app::KardApp;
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
fn shift_enter_starts_inline_card_in_focused_list() {
    let mut app = KardApp::seeded();
    let todo = app.focus.list.unwrap();
    press_with_mod(&mut app, Key::Enter, Modifiers::SHIFT);
    assert!(matches!(
        app.inline_edit,
        Some(InlineEdit::NewCard { list, .. }) if list == todo
    ));
}

#[test]
fn delete_key_archives_focused_card() {
    let mut app = KardApp::seeded();
    let first = app.focus.card.unwrap();
    let title = card_title(&app, first);
    press(&mut app, Key::Delete);
    assert!(app.locate_card(first).is_none());
    assert_eq!(app.archive.len(), 1);
    assert_eq!(app.archive[0].title, title);
    assert!(app.dirty && app.archive_dirty);
}

#[test]
fn question_mark_toggles_help_overlay() {
    let mut app = KardApp::seeded();
    press_with_mod(&mut app, Key::Questionmark, Modifiers::SHIFT);
    assert!(app.help_open);
}

#[test]
fn move_card_before_reorders_within_and_across_lists() {
    let mut app = KardApp::seeded();
    let todo = app.current_lists()[0].id;
    let doing = app.current_lists()[1].id;
    let first = app.current_lists()[0].cards[0].id;
    let second = app.current_lists()[0].cards[1].id;
    let doing_first = app.current_lists()[1].cards[0].id;

    app.apply_action(UiAction::MoveCardBefore {
        card: first,
        to_list: todo,
        before: None,
    });
    let todo_ids: Vec<CardId> = app.current_lists()[0].cards.iter().map(|c| c.id).collect();
    assert_eq!(todo_ids, vec![second, first]);

    app.apply_action(UiAction::MoveCardBefore {
        card: first,
        to_list: todo,
        before: Some(second),
    });
    let todo_ids: Vec<CardId> = app.current_lists()[0].cards.iter().map(|c| c.id).collect();
    assert_eq!(todo_ids, vec![first, second]);

    app.apply_action(UiAction::MoveCardBefore {
        card: second,
        to_list: doing,
        before: Some(doing_first),
    });
    assert_eq!(app.current_lists()[1].cards[0].id, second);
    assert_eq!(app.current_lists()[1].cards[1].id, doing_first);
    assert_eq!(app.focus.list, Some(doing));
    assert_eq!(app.focus.card, Some(second));
}

#[test]
fn deleting_list_archives_its_cards() {
    let mut app = KardApp::seeded();
    let todo = app.current_lists()[0].id;
    let count = app.current_lists()[0].cards.len();
    app.apply_action(UiAction::DeleteList(todo));
    assert!(app.list_index(todo).is_none());
    assert_eq!(app.archive.len(), count);
    assert!(app.archive.iter().all(|card| card.list_id == todo));
    assert!(app.archive_dirty);
}

#[test]
fn export_import_roundtrips_workspace_and_rejects_bad_versions() {
    let mut app = KardApp::seeded();
    {
        let board = app.current_board_mut().unwrap();
        board.title = "Imported workspace".to_string();
        board.background = Some(Background::Solid {
            color: "#3b82f6".to_string(),
        });
    }
    let archived_id = app.current_lists()[0].cards[1].id;
    app.apply_action(UiAction::ArchiveCard(archived_id));

    let path = std::env::temp_dir().join(format!(
        "kard-export-test-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    app.export_to_path(&path).unwrap();

    let mut target = KardApp::seeded();
    target.import_from_path(&path).unwrap();
    assert_eq!(target.current_board().unwrap().title, "Imported workspace");
    assert_eq!(
        target.current_board().unwrap().background,
        app.current_board().unwrap().background
    );
    assert_eq!(target.current_lists().len(), app.current_lists().len());
    assert_eq!(
        target.current_lists()[0].cards.len(),
        app.current_lists()[0].cards.len()
    );
    assert_eq!(target.archive.len(), 1);
    assert_eq!(target.archive[0].title, "Buy groceries");

    let bad = crate::data::ExportBundle {
        version: 3,
        exported_at: String::new(),
        data: target.export_bundle().data,
    };
    assert!(target.import_bundle(bad).is_err());

    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(storage::backup_path_for(&path));
}

#[test]
fn exported_atimestamp_is_iso_like_and_today_has_expected_shape() {
    assert!(crate::data::today_date_string().len() == 10);
    let bundle = KardApp::seeded().export_bundle();
    assert!(bundle.exported_at.ends_with('Z'));
    assert!(bundle.exported_at.contains('T'));
    assert_eq!(bundle.version, crate::data::EXPORT_VERSION);
}

#[test]
fn create_select_switch_and_delete_boards() {
    let mut app = KardApp::seeded();
    let first = app.current_board_id.unwrap();
    assert_eq!(app.boards.len(), 1);
    assert_eq!(app.current_board().unwrap().title, "My Board");

    app.apply_action(UiAction::CreateBoard {
        title: "  Second board  ".to_string(),
    });
    assert_eq!(app.boards.len(), 2);
    let second = app.current_board_id.unwrap();
    assert_ne!(second, first);
    assert_eq!(app.current_board().unwrap().title, "Second board");
    assert!(app.current_lists().is_empty());

    app.apply_action(UiAction::CreateListInline {
        title: "List B".to_string(),
    });
    let second_list = app.current_lists()[0].id;
    app.apply_action(UiAction::CreateCardInline {
        list: second_list,
        title: "Card B".to_string(),
    });
    app.current_board_mut().unwrap().background = Some(Background::Solid {
        color: "#111111".to_string(),
    });

    app.apply_action(UiAction::SelectBoard(first));
    assert_eq!(app.current_board_id, Some(first));
    assert_eq!(app.current_lists().len(), 3);
    assert_eq!(app.current_lists()[0].title, "To Do");
    assert_eq!(app.current_board().unwrap().background, None);

    app.switch_board(1);
    assert_eq!(app.current_board_id, Some(second));
    app.switch_board(1);
    assert_eq!(app.current_board_id, Some(first));

    app.apply_action(UiAction::ArchiveCard(app.current_lists()[0].cards[0].id));
    assert_eq!(app.archive.len(), 1);
    assert_eq!(app.archive[0].board_id, Some(first));

    app.apply_action(UiAction::SelectBoard(second));
    assert_eq!(app.archived_count_for_current_board(), 0);
    app.apply_action(UiAction::ArchiveCard(app.current_lists()[0].cards[0].id));
    assert_eq!(app.archived_count_for_current_board(), 1);
    assert_eq!(app.archive[0].board_id, Some(second));

    app.apply_action(UiAction::DeleteBoard(second));
    assert!(app.board_index(second).is_none());
    assert_eq!(app.current_board_id, Some(first));
    assert_eq!(app.archive.len(), 1);
    assert_eq!(app.archive[0].board_id, Some(first));
}

#[test]
fn deleting_a_board_requires_confirmation_request() {
    let mut app = KardApp::seeded();
    let first = app.current_board_id.unwrap();
    app.apply_action(UiAction::RequestDeleteBoard(first));
    assert_eq!(app.pending_delete_board, Some(first));
    assert_eq!(app.boards.len(), 1);

    app.apply_action(UiAction::RequestDeleteBoard(BoardId(9999)));
    assert_eq!(app.pending_delete_board, Some(first));

    app.apply_action(UiAction::DeleteBoard(first));
    assert!(app.boards.is_empty());
    assert_eq!(app.pending_delete_board, None);
}

#[test]
fn ctrl_arrow_keys_switch_boards() {
    let mut app = KardApp::seeded();
    let first = app.current_board_id.unwrap();
    app.apply_action(UiAction::CreateBoard {
        title: "Second".to_string(),
    });
    let second = app.current_board_id.unwrap();

    press_with_mod(&mut app, Key::ArrowUp, Modifiers::COMMAND);
    assert_eq!(app.current_board_id, Some(first));
    press_with_mod(&mut app, Key::ArrowDown, Modifiers::COMMAND);
    assert_eq!(app.current_board_id, Some(second));
    press_with_mod(&mut app, Key::ArrowDown, Modifiers::COMMAND);
    assert_eq!(app.current_board_id, Some(first));
}

#[test]
fn start_new_board_expands_sidebar_and_opens_inline_input() {
    let mut app = KardApp::seeded();
    app.sidebar_collapsed = true;
    app.apply_action(UiAction::StartNewBoard);
    assert!(!app.sidebar_collapsed);
    assert_eq!(app.creating_board.as_deref(), Some(""));
    assert!(app.new_board_focus);
}

#[test]
fn deleting_last_board_allows_creating_a_fresh_one() {
    let mut app = KardApp::seeded();
    let first = app.current_board_id.unwrap();
    app.apply_action(UiAction::DeleteBoard(first));
    assert!(app.boards.is_empty());
    assert_eq!(app.current_board_id, None);
    assert!(app.current_lists().is_empty());

    app.apply_action(UiAction::CreateBoard {
        title: "Fresh".to_string(),
    });
    let fresh = app.current_board_id.unwrap();
    assert_eq!(app.boards.len(), 1);
    assert_eq!(app.current_board().unwrap().title, "Fresh");
    assert!(app.current_lists().is_empty());
    assert_eq!(app.focus, Focus::default());
    assert_eq!(app.boards[0].id, fresh);
}

#[test]
fn legacy_state_and_export_migrate_to_a_board() {
    let legacy_state = PersistedState {
        version: 2,
        next_id: 7,
        current_board_id: None,
        boards: Vec::new(),
        title: "Legacy workspace".to_string(),
        background: Some(Background::Solid {
            color: "#3b82f6".to_string(),
        }),
        lists: vec![List {
            id: ListId(2),
            title: "Legacy list".to_string(),
            color: PaletteColor::Blue,
            cards: vec![Card {
                id: CardId(3),
                title: "Legacy card".to_string(),
                description: String::new(),
                color: PaletteColor::Slate,
            }],
        }],
    };
    let migrated = KardApp::from_persisted(legacy_state);
    assert_eq!(migrated.boards.len(), 1);
    assert_eq!(migrated.current_board().unwrap().title, "Legacy workspace");
    assert_eq!(
        migrated.current_board().unwrap().background,
        Some(Background::Solid {
            color: "#3b82f6".to_string()
        })
    );
    assert_eq!(migrated.current_lists().len(), 1);
    assert_eq!(migrated.current_lists()[0].cards.len(), 1);
    assert!(migrated.current_board_id.is_some());
    assert!(migrated.next_id > 3);

    let legacy_export = crate::data::ExportBundle {
        version: 1,
        exported_at: String::new(),
        data: crate::data::ExportData {
            boards: Vec::new(),
            current_board_id: None,
            title: "Exported legacy".to_string(),
            background: None,
            next_id: 10,
            lists: vec![List {
                id: ListId(8),
                title: "Exported list".to_string(),
                color: PaletteColor::Green,
                cards: Vec::new(),
            }],
            archived_cards: Vec::new(),
        },
    };
    let mut app = KardApp::seeded();
    app.import_bundle(legacy_export).unwrap();
    assert_eq!(app.boards.len(), 1);
    assert_eq!(app.current_board().unwrap().title, "Exported legacy");
    assert_eq!(app.current_lists()[0].title, "Exported list");
}

#[test]
fn multiple_boards_roundtrip_through_state_file() {
    let mut app = KardApp::seeded();
    let first = app.current_board_id.unwrap();
    app.apply_action(UiAction::CreateBoard {
        title: "Second board".to_string(),
    });
    let second = app.current_board_id.unwrap();
    app.apply_action(UiAction::CreateListInline {
        title: "Second list".to_string(),
    });
    app.current_board_mut().unwrap().background = Some(Background::Solid {
        color: "#22c55e".to_string(),
    });

    let path = std::env::temp_dir().join(format!(
        "kard-boards-test-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    app.save_to_path(&path).unwrap();
    let loaded = KardApp::load_from_path(&path).unwrap();
    assert_eq!(loaded.boards.len(), 2);
    assert_eq!(loaded.current_board_id, Some(second));
    assert_eq!(loaded.boards[0].id, first);
    assert_eq!(loaded.current_board().unwrap().title, "Second board");
    assert_eq!(loaded.current_lists()[0].title, "Second list");
    assert_eq!(
        loaded.current_board().unwrap().background,
        Some(Background::Solid {
            color: "#22c55e".to_string()
        })
    );
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(storage::backup_path_for(&path));
}
