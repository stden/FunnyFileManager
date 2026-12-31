//! Purpose: Rendering and mouse geometry tests for the Holiday effects studio modal.

use ratatui::Terminal;

use crate::models::{AnimationTick, App, CalendarDay, HolidayDialog, HolidayMode, Overlay};
use crate::mouse::DialogTarget;
use crate::test_support::{buffer_text, WritableTestBackend};
use crate::ui::ui;

fn test_app() -> App {
    App::new().expect("app")
}

fn draw_studio(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(WritableTestBackend::new(width, height)).expect("terminal");
    terminal.draw(|f| ui(f, app)).expect("draw");
    buffer_text(&terminal)
}

#[test]
fn holiday_studio_renders_christmas_tree_modes_and_mouse_hit_regions() {
    let mut app = test_app();
    app.holiday.mode = HolidayMode::Festive;
    app.holiday.tick = AnimationTick::new(4);
    app.set_overlay(Overlay::Holiday(Box::new(HolidayDialog::open(
        HolidayMode::Festive,
        CalendarDay::new(12, 25),
    ))));

    let screen = draw_studio(&mut app, 90, 30);
    assert!(screen.contains("Christmas & New Year Studio"));
    assert!(screen.contains("Merry Christmas!"));
    assert!(screen.contains("[•] Festive All"));
    assert!(screen.contains("Intensity:"));

    app.holiday.tick = AnimationTick::new(2);
    let _warm_star = draw_studio(&mut app, 90, 30);

    let body = app.dialog_mouse.body.expect("body geometry");
    assert_eq!(app.dialog_mouse.hit(body.x, body.y), DialogTarget::Row(0));
    let &(btn_idx, btn_x, _) = app.dialog_mouse.buttons.first().expect("burst button");
    assert_eq!(btn_idx, 0);
    assert_eq!(
        app.dialog_mouse.hit(btn_x, app.dialog_mouse.buttons_y),
        DialogTarget::Button(0)
    );
}

#[test]
fn holiday_studio_adapts_to_compact_and_tiny_screens() {
    let mut app = test_app();
    app.holiday.tick = AnimationTick::new(2);
    app.set_overlay(Overlay::Holiday(Box::new(HolidayDialog::open(
        HolidayMode::Snowfall,
        CalendarDay::new(1, 1),
    ))));

    let compact = draw_studio(&mut app, 44, 13);
    assert!(compact.contains("Happy New Year!"));
    assert!(draw_studio(&mut app, 44, 11).contains("Happy New Year!"));

    assert_eq!(draw_studio(&mut app, 20, 8).lines().count(), 8);
    assert!(app.dialog_mouse.area.is_none());
}
