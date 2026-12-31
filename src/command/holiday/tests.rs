//! Purpose: Unit tests for parsing `:holiday`, `:christmas`, `:newyear`, and `:snow`.

use super::*;

#[test]
fn parses_holiday_and_christmas_commands() {
    assert_eq!(
        Command::parse("holiday"),
        Command::Holiday(HolidayCommand::Open)
    );
    assert_eq!(
        Command::parse("christmas"),
        Command::Holiday(HolidayCommand::Open)
    );
    assert_eq!(
        Command::parse("holiday toggle"),
        Command::Holiday(HolidayCommand::Toggle)
    );
    assert_eq!(
        Command::parse("holiday burst"),
        Command::Holiday(HolidayCommand::Burst)
    );
    assert_eq!(
        Command::parse("holiday snow"),
        Command::Holiday(HolidayCommand::SetMode(HolidayMode::Snowfall))
    );
    assert_eq!(
        Command::parse("holiday blizzard"),
        Command::Holiday(HolidayCommand::SetIntensity(HolidayIntensity::Blizzard))
    );
}

#[test]
fn parses_snow_and_newyear_aliases() {
    assert_eq!(
        Command::parse("snow"),
        Command::Holiday(HolidayCommand::SetMode(HolidayMode::Snowfall))
    );
    assert_eq!(
        Command::parse("snow off"),
        Command::Holiday(HolidayCommand::SetMode(HolidayMode::Off))
    );
    assert_eq!(
        Command::parse("snow gentle"),
        Command::Holiday(HolidayCommand::SetIntensity(HolidayIntensity::Gentle))
    );
    assert_eq!(
        Command::parse("newyear"),
        Command::Holiday(HolidayCommand::SetMode(HolidayMode::Fireworks))
    );
    assert_eq!(
        Command::parse("newyear burst"),
        Command::Holiday(HolidayCommand::Burst)
    );
}

#[test]
fn rejects_invalid_arguments_and_extra_tokens_with_usage() {
    for bad in [
        "christmas extra",
        "christmas one two",
        "snow unknown",
        "snow one two",
        "newyear nope",
        "newyear one two",
        "holiday unknown",
        "holiday festive extra",
    ] {
        assert!(
            matches!(Command::parse(bad), Command::Invalid { .. }),
            "expected invalid command for {bad:?}"
        );
    }
}
