//! Purpose: Parse `:holiday`, `:christmas`, `:newyear`, and `:snow` commands.

use super::Command;
use crate::models::{HolidayIntensity, HolidayMode};

const HOLIDAY_USAGE: &str =
    "holiday [festive|snow|garland|fireworks|off|toggle|burst|gentle|normal|blizzard]";
const CHRISTMAS_USAGE: &str = "christmas takes no arguments";
const SNOW_USAGE: &str = "snow [gentle|normal|blizzard|off]";
const NEWYEAR_USAGE: &str = "newyear [burst|off|gentle|normal|blizzard]";

/// Subcommands accepted by `:holiday`, `:christmas`, `:newyear`, and `:snow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HolidayCommand {
    Open,
    SetMode(HolidayMode),
    SetIntensity(HolidayIntensity),
    Toggle,
    Burst,
}

pub(super) fn parse(cmd: &str, input: &str, parts: &mut std::str::SplitWhitespace<'_>) -> Command {
    let first = parts.next();
    if parts.next().is_some() {
        return Command::invalid(input, usage_for(cmd));
    }
    match cmd {
        "christmas" => match first {
            None => Command::Holiday(HolidayCommand::Open),
            Some(_) => Command::invalid(input, CHRISTMAS_USAGE),
        },
        "snow" => parse_snow(input, first),
        "newyear" => parse_newyear(input, first),
        _ => parse_holiday(input, first),
    }
}

fn usage_for(cmd: &str) -> &'static str {
    match cmd {
        "christmas" => CHRISTMAS_USAGE,
        "snow" => SNOW_USAGE,
        "newyear" => NEWYEAR_USAGE,
        _ => HOLIDAY_USAGE,
    }
}

fn parse_snow(input: &str, arg: Option<&str>) -> Command {
    match arg {
        None => Command::Holiday(HolidayCommand::SetMode(HolidayMode::Snowfall)),
        Some(raw) if raw.eq_ignore_ascii_case("off") => {
            Command::Holiday(HolidayCommand::SetMode(HolidayMode::Off))
        }
        Some(raw) => HolidayIntensity::parse(raw).map_or_else(
            || Command::invalid(input, SNOW_USAGE),
            |level| Command::Holiday(HolidayCommand::SetIntensity(level)),
        ),
    }
}

fn parse_newyear(input: &str, arg: Option<&str>) -> Command {
    match arg {
        None => Command::Holiday(HolidayCommand::SetMode(HolidayMode::Fireworks)),
        Some(raw) => parse_holiday_arg(raw)
            .map_or_else(|| Command::invalid(input, NEWYEAR_USAGE), Command::Holiday),
    }
}

fn parse_holiday(input: &str, arg: Option<&str>) -> Command {
    let Some(raw) = arg else {
        return Command::Holiday(HolidayCommand::Open);
    };
    parse_holiday_arg(raw).map_or_else(|| Command::invalid(input, HOLIDAY_USAGE), Command::Holiday)
}

fn parse_holiday_arg(raw: &str) -> Option<HolidayCommand> {
    if raw.eq_ignore_ascii_case("toggle") {
        return Some(HolidayCommand::Toggle);
    }
    if raw.eq_ignore_ascii_case("burst") {
        return Some(HolidayCommand::Burst);
    }
    if let Some(mode) = HolidayMode::parse(raw) {
        return Some(HolidayCommand::SetMode(mode));
    }
    HolidayIntensity::parse(raw).map(HolidayCommand::SetIntensity)
}

#[cfg(test)]
mod tests;
