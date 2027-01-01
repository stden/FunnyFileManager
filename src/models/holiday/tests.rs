//! Purpose: Unit tests for holiday modes, calendar season greetings, ticks, and dialog state.

use super::*;

#[test]
fn calendar_season_and_greetings_cover_all_holiday_windows() {
    assert_eq!(CalendarDay::new(12, 14).season(), SeasonStatus::OffSeason);
    assert_eq!(
        CalendarDay::new(12, 15).season(),
        SeasonStatus::HolidaySeason
    );
    assert_eq!(
        CalendarDay::new(1, 14).season(),
        SeasonStatus::HolidaySeason
    );
    assert_eq!(CalendarDay::new(1, 15).season(), SeasonStatus::OffSeason);

    assert!(CalendarDay::new(12, 25)
        .greeting()
        .contains("Merry Christmas"));
    assert!(CalendarDay::new(12, 31)
        .greeting()
        .contains("New Year's Eve"));
    assert!(CalendarDay::new(1, 1).greeting().contains("Happy New Year"));
    assert!(CalendarDay::new(12, 10).greeting().contains("Countdown"));
    assert!(CalendarDay::new(1, 10).greeting().contains("Wonderland"));
    assert!(CalendarDay::new(7, 4).greeting().contains("Studio"));
}

#[test]
fn mode_parse_labels_and_capabilities() {
    for mode in HolidayMode::ALL {
        assert_ne!(mode.label(), "");
        assert_ne!(mode.short_label(), "");
        assert_eq!(mode.has_winter_tint(), mode.is_active());
    }
    assert_eq!(
        HolidayMode::parse(" christmas "),
        Some(HolidayMode::Festive)
    );
    assert_eq!(HolidayMode::parse("snow"), Some(HolidayMode::Snowfall));
    assert_eq!(HolidayMode::parse("lights"), Some(HolidayMode::Garland));
    assert_eq!(HolidayMode::parse("newyear"), Some(HolidayMode::Fireworks));
    assert_eq!(HolidayMode::parse("off"), Some(HolidayMode::Off));
    assert_eq!(HolidayMode::parse("unknown"), None);
    assert!(HolidayMode::Festive.has_snow() && HolidayMode::Festive.has_garland());
    assert!(HolidayMode::Festive.has_fireworks());
    assert!(!HolidayMode::Off.is_active());
}

#[test]
fn intensity_parse_cycle_and_weights() {
    assert_eq!(
        HolidayIntensity::parse("low"),
        Some(HolidayIntensity::Gentle)
    );
    assert_eq!(
        HolidayIntensity::parse("normal"),
        Some(HolidayIntensity::Normal)
    );
    assert_eq!(
        HolidayIntensity::parse("max"),
        Some(HolidayIntensity::Blizzard)
    );
    assert_eq!(HolidayIntensity::parse("?"), None);
    assert_eq!(HolidayIntensity::Gentle.next(), HolidayIntensity::Normal);
    assert_eq!(HolidayIntensity::Normal.next(), HolidayIntensity::Blizzard);
    assert_eq!(HolidayIntensity::Blizzard.next(), HolidayIntensity::Gentle);
    assert_eq!(HolidayIntensity::Gentle.prev(), HolidayIntensity::Blizzard);
    assert_eq!(HolidayIntensity::Normal.prev(), HolidayIntensity::Gentle);
    assert_eq!(HolidayIntensity::Blizzard.prev(), HolidayIntensity::Normal);
    assert_eq!(HolidayIntensity::Gentle.label(), "Gentle");
    assert_eq!(HolidayIntensity::Normal.label(), "Normal");
    assert_eq!(HolidayIntensity::Blizzard.label(), "Blizzard");
    assert!(HolidayIntensity::Blizzard.snow_divisor() < HolidayIntensity::Gentle.snow_divisor());
    assert_eq!(HolidayIntensity::Blizzard.firework_slots(), 3);
}

#[test]
fn state_startup_and_burst_ticks_work() {
    let dec = CalendarDay::new(12, 24);
    let summer = CalendarDay::new(7, 1);
    assert_eq!(
        HolidayState::for_startup(dec, None).mode,
        HolidayMode::Festive
    );
    assert_eq!(
        HolidayState::for_startup(summer, None).mode,
        HolidayMode::Off
    );
    assert_eq!(
        HolidayState::for_startup(dec, Some("off")).mode,
        HolidayMode::Off
    );
    assert_eq!(
        HolidayState::for_startup(summer, Some("fireworks")).mode,
        HolidayMode::Fireworks
    );

    let mut state = HolidayState {
        tick: AnimationTick::new(5),
        ..HolidayState::default()
    };
    state.trigger_burst();
    assert_eq!(state.burst_origin_tick, Some(AnimationTick::new(5)));
    for _ in 0..17 {
        state.advance_tick();
    }
    assert!(state.burst_origin_tick.is_some());
    state.advance_tick();
    assert_eq!(state.burst_origin_tick, None);
}

#[test]
fn holiday_dialog_selection_and_wrapping_work() {
    let mut dialog = HolidayDialog::open(HolidayMode::Off, CalendarDay::new(12, 24));
    assert_eq!(dialog.selected_mode(), HolidayMode::Off);
    assert_eq!(dialog.move_by(1), HolidayMode::Festive);
    assert_eq!(dialog.move_by(-1), HolidayMode::Off);
    assert_eq!(dialog.select(2), Some(HolidayMode::Garland));
    assert_eq!(dialog.select(99), None);
}
