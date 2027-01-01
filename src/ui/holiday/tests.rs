//! Purpose: Rendering tests for ambient Christmas & New Year effects across modes and themes.

use ratatui::Terminal;

use crate::command::language::SettingsPage;
use crate::models::{AnimationTick, App, DirEntry, HolidayIntensity, HolidayMode, Panel, ViewMode};
use crate::test_support::{buffer_text, WritableTestBackend};
use crate::ui::ui;

fn test_app() -> App {
    App::new().expect("app")
}

fn app_with_file(name: &str) -> App {
    let panel = Panel::from_entries(
        std::path::PathBuf::from("/winter"),
        vec![DirEntry {
            name: name.to_owned(),
            ..DirEntry::default()
        }],
    );
    App::with_panels(panel.clone(), panel)
}

fn draw(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(WritableTestBackend::new(width, height)).expect("terminal");
    terminal.draw(|f| ui(f, app)).expect("draw");
    buffer_text(&terminal)
}

#[test]
fn festive_snow_garland_and_fireworks_preserve_panel_entries_and_animate() {
    let mut app = app_with_file("notes.txt");
    assert!(draw(&mut app, 100, 30).contains("notes.txt"));
    app.holiday.mode = HolidayMode::Festive;
    app.holiday.intensity = HolidayIntensity::Blizzard;
    app.holiday.trigger_burst();

    let mut frames = Vec::new();
    for tick in 0..20 {
        app.holiday.tick = AnimationTick::new(tick);
        let screen = draw(&mut app, 100, 30);
        assert!(
            screen.contains("notes.txt"),
            "file entry obscured on tick {tick}"
        );
        frames.push(screen);
    }
    assert_ne!(frames[0], frames[7]);
    assert!(frames[0].contains('★') || frames[0].contains('✦'));
}

#[test]
fn console_view_alternate_themes_and_single_modes_render_cleanly() {
    let mut app = test_app();
    for mode in [
        HolidayMode::Snowfall,
        HolidayMode::Garland,
        HolidayMode::Fireworks,
    ] {
        app.holiday.mode = mode;
        app.holiday.intensity = HolidayIntensity::Gentle;
        for tick in [1_u64, 6, 11, 15] {
            app.holiday.tick = AnimationTick::new(tick);
            assert_ne!(draw(&mut app, 90, 26), "");
        }
    }
    app.holiday.mode = HolidayMode::Festive;
    app.view = ViewMode::Console;
    app.settings
        .set(SettingsPage::Colors, "black")
        .expect("black theme");
    assert_ne!(draw(&mut app, 80, 24), "");
}

#[test]
fn gray_theme_narrow_widths_and_clipped_fireworks_render_cleanly() {
    let mut app = test_app();
    app.holiday.mode = HolidayMode::Festive;
    app.holiday.intensity = HolidayIntensity::Gentle;
    app.settings
        .set(SettingsPage::Colors, "gray")
        .expect("gray theme");
    assert_ne!(draw(&mut app, 90, 26), "");
    assert_ne!(draw(&mut app, 40, 10), "");
    app.holiday.trigger_burst();
    app.holiday.tick = AnimationTick::new(10);
    assert_ne!(draw(&mut app, 18, 10), "");
    assert_ne!(draw(&mut app, 14, 10), "");
    assert_ne!(draw(&mut app, 10, 5), "");
    assert_ne!(draw(&mut app, 20, 4), "");
}
