//! Purpose: Unit tests for the Holiday effects studio modal input handler.

use super::*;
use crate::models::HolidayIntensity;

fn test_app() -> App {
    App::new().expect("app")
}

#[test]
fn non_holiday_overlay_returns_false() {
    let mut app = test_app();
    assert!(!process(&mut app, KeyCode::Enter, KeyModifiers::NONE));
}

#[test]
fn navigation_intensity_burst_digits_and_close_update_holiday_state() {
    let mut app = test_app();
    crate::ops::holiday::open(&mut app);
    assert_eq!(app.holiday.mode, HolidayMode::Festive);

    assert!(process(&mut app, KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(app.holiday.mode, HolidayMode::Snowfall);

    assert!(process(&mut app, KeyCode::Char(' '), KeyModifiers::NONE));
    assert_eq!(app.holiday.mode, HolidayMode::Festive);
    assert!(app.holiday.burst_origin_tick.is_some());

    assert!(process(&mut app, KeyCode::Char('4'), KeyModifiers::NONE));
    assert_eq!(app.holiday.mode, HolidayMode::Fireworks);

    assert!(process(&mut app, KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(app.holiday.mode, HolidayMode::Garland);

    assert!(process(&mut app, KeyCode::Right, KeyModifiers::NONE));
    assert_eq!(app.holiday.intensity, HolidayIntensity::Blizzard);
    assert!(process(&mut app, KeyCode::Left, KeyModifiers::NONE));
    assert_eq!(app.holiday.intensity, HolidayIntensity::Normal);
}

#[test]
fn digits_vim_keys_burst_and_q_control_holiday_studio() {
    let mut app = test_app();
    crate::ops::holiday::open(&mut app);
    assert!(process(&mut app, KeyCode::Char('k'), KeyModifiers::NONE));
    assert!(process(&mut app, KeyCode::Char('j'), KeyModifiers::NONE));
    assert!(process(&mut app, KeyCode::Char('i'), KeyModifiers::NONE));
    assert!(process(&mut app, KeyCode::Char('3'), KeyModifiers::NONE));
    assert_eq!(app.holiday.mode, HolidayMode::Garland);
    assert!(process(&mut app, KeyCode::Char('5'), KeyModifiers::NONE));
    assert_eq!(app.holiday.mode, HolidayMode::Off);
    assert!(process(&mut app, KeyCode::Char('1'), KeyModifiers::NONE));
    assert!(process(&mut app, KeyCode::Char(' '), KeyModifiers::NONE));
    assert!(process(&mut app, KeyCode::Char('x'), KeyModifiers::NONE));
    assert!(process(&mut app, KeyCode::Char('q'), KeyModifiers::NONE));
    assert!(!app.overlay.is_active());
}
