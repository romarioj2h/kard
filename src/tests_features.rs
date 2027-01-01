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
    let todo = app.lists[0].id;
    let doing = app.lists[1].id;
    let first = app.lists[0].cards[0].id;
    let second = app.lists[0].cards[1].id;
    let doing_first = app.lists[1].cards[0].id;

    app.apply_action(UiAction::MoveCardBefore {
        card: first,
        to_list: todo,
        before: None,
    });
    let todo_ids: Vec<CardId> = app.lists[0].cards.iter().map(|c| c.id).collect();
    assert_eq!(todo_ids, vec![second, first]);

    app.apply_action(UiAction::MoveCardBefore {
        card: first,
        to_list: todo,
        before: Some(second),
    });
    let todo_ids: Vec<CardId> = app.lists[0].cards.iter().map(|c| c.id).collect();
    assert_eq!(todo_ids, vec![first, second]);

    app.apply_action(UiAction::MoveCardBefore {
        card: second,
        to_list: doing,
        before: Some(doing_first),
    });
    assert_eq!(app.lists[1].cards[0].id, second);
    assert_eq!(app.lists[1].cards[1].id, doing_first);
    assert_eq!(app.focus.list, Some(doing));
    assert_eq!(app.focus.card, Some(second));
}

#[test]
fn deleting_list_archives_its_cards() {
    let mut app = KardApp::seeded();
    let todo = app.lists[0].id;
    let count = app.lists[0].cards.len();
    app.apply_action(UiAction::DeleteList(todo));
    assert!(app.list_index(todo).is_none());
    assert_eq!(app.archive.len(), count);
    assert!(app.archive.iter().all(|card| card.list_id == todo));
    assert!(app.archive_dirty);
}

#[test]
fn export_import_roundtrips_workspace_and_rejects_bad_versions() {
    let mut app = KardApp::seeded();
    app.title = "Imported workspace".to_string();
    app.background = Some(Background::Solid {
        color: "#3b82f6".to_string(),
    });
    let archived_id = app.lists[0].cards[1].id;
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
    assert_eq!(target.title, "Imported workspace");
    assert_eq!(target.background, app.background);
    assert_eq!(target.lists.len(), app.lists.len());
    assert_eq!(target.lists[0].cards.len(), app.lists[0].cards.len());
    assert_eq!(target.archive.len(), 1);
    assert_eq!(target.archive[0].title, "Buy groceries");

    let bad = crate::data::ExportBundle {
        version: 2,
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
    assert_eq!(bundle.version, 1);
}
