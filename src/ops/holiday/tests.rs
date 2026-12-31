//! Purpose: Unit tests for `ops::holiday` startup initialization, commands, and studio modal.

use super::*;

fn test_app() -> App {
    App::new().expect("app")
}

#[test]
fn init_with_env_sets_season_default_and_respects_overrides() {
    let mut app = test_app();
    init_with_env(&mut app, CalendarDay::new(12, 25), None);
    assert_eq!(app.holiday.mode, HolidayMode::Festive);
    assert!(app.holiday.burst_origin_tick.is_some());

    init_with_env(&mut app, CalendarDay::new(6, 15), None);
    assert_eq!(app.holiday.mode, HolidayMode::Off);

    init_with_env(&mut app, CalendarDay::new(12, 25), Some("off"));
    assert_eq!(app.holiday.mode, HolidayMode::Off);

    init_live(&mut app);
    assert!(matches!(
        app.holiday.mode,
        HolidayMode::Festive
            | HolidayMode::Off
            | HolidayMode::Snowfall
            | HolidayMode::Garland
            | HolidayMode::Fireworks
    ));
}

#[test]
fn execute_covers_open_mode_intensity_toggle_and_burst() {
    let mut app = test_app();
    execute(&mut app, HolidayCommand::Open);
    assert_eq!(app.holiday.mode, HolidayMode::Festive);
    assert!(matches!(app.overlay, Overlay::Holiday(_)));
    app.close_overlay();

    execute(&mut app, HolidayCommand::Toggle);
    assert_eq!(app.holiday.mode, HolidayMode::Off);
    execute(&mut app, HolidayCommand::Toggle);
    assert_eq!(app.holiday.mode, HolidayMode::Festive);

    execute(&mut app, HolidayCommand::SetMode(HolidayMode::Off));
    execute(
        &mut app,
        HolidayCommand::SetIntensity(HolidayIntensity::Blizzard),
    );
    assert_eq!(app.holiday.mode, HolidayMode::Festive);
    assert_eq!(app.holiday.intensity, HolidayIntensity::Blizzard);
}

#[test]
fn execute_covers_burst_already_active_open_and_command_dispatch() {
    let mut app = test_app();
    execute(&mut app, HolidayCommand::SetMode(HolidayMode::Off));
    execute(&mut app, HolidayCommand::Burst);
    assert_eq!(app.holiday.mode, HolidayMode::Fireworks);

    execute(&mut app, HolidayCommand::SetMode(HolidayMode::Snowfall));
    execute(&mut app, HolidayCommand::Burst);
    assert_eq!(app.holiday.mode, HolidayMode::Festive);
    execute(&mut app, HolidayCommand::Burst);
    execute(
        &mut app,
        HolidayCommand::SetIntensity(HolidayIntensity::Normal),
    );
    execute(&mut app, HolidayCommand::Open);
    assert!(matches!(app.overlay, Overlay::Holiday(_)));
    app.close_overlay();
    assert!(crate::ops::execute_command(&mut app, "holiday nope").is_err());
    crate::ops::execute_command(&mut app, "holiday garland").expect("dispatch holiday");
    assert_eq!(app.holiday.mode, HolidayMode::Garland);
}
