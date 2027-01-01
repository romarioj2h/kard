use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};

use crate::background_picker::show_background_picker;
use crate::model::Background;

fn frame(
    ctx: &Context,
    bg: &mut Option<Background>,
    tab: &mut u8,
    custom: &mut String,
    events: Vec<Event>,
) {
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0))),
        events,
        ..Default::default()
    };
    let _ = ctx.run_ui(raw, |_ui| {
        let _ = show_background_picker(ctx, bg, tab, custom);
    });
}

#[test]
fn solid_preset_click_updates_background() {
    let ctx = Context::default();
    crate::theme::install_fonts(&ctx);
    crate::theme::install_style(&ctx);
    let mut bg = None;
    let mut tab = 0u8;
    let mut custom = "#3b82f6".to_string();
    frame(&ctx, &mut bg, &mut tab, &mut custom, Vec::new());
    frame(&ctx, &mut bg, &mut tab, &mut custom, Vec::new());
    let pos = Pos2::new(831.0, 158.0);
    frame(
        &ctx,
        &mut bg,
        &mut tab,
        &mut custom,
        vec![Event::PointerMoved(pos)],
    );
    frame(
        &ctx,
        &mut bg,
        &mut tab,
        &mut custom,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(
        &ctx,
        &mut bg,
        &mut tab,
        &mut custom,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(matches!(bg, Some(Background::Solid { .. })));
}
