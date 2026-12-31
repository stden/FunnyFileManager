//! Purpose: Holiday effect modes, intensity levels, calendar season, and animation clock.

mod intensity;
mod state;

pub use intensity::HolidayIntensity;
pub use state::{HolidayDialog, HolidayState};

#[cfg(test)]
mod tests;

/// Monotonic frame counter driving deterministic holiday animations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct AnimationTick(u64);

impl AnimationTick {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn new(tick: u64) -> Self {
        Self(tick)
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// Whether the local calendar falls inside the Christmas/New Year season.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeasonStatus {
    OffSeason,
    HolidaySeason,
}

/// Local calendar month and day used for seasonal greetings and auto-activation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDay {
    pub month: u8,
    pub day: u8,
}

impl CalendarDay {
    #[must_use]
    pub const fn new(month: u8, day: u8) -> Self {
        Self { month, day }
    }

    #[must_use]
    pub const fn season(self) -> SeasonStatus {
        match (self.month, self.day) {
            (12, 15..=31) | (1, 1..=14) => SeasonStatus::HolidaySeason,
            _ => SeasonStatus::OffSeason,
        }
    }

    #[must_use]
    pub const fn greeting(self) -> &'static str {
        match (self.month, self.day) {
            (12, 24..=26) => "Merry Christmas! ★ May Your Panels Glow Bright",
            (12, 31) => "New Year's Eve! ✦ Countdown to Midnight",
            (1, 1..=7) => "Happy New Year! ★ Wishing You Joy & Clean Diffs",
            (12, 1..=30) => "Holiday Season Countdown ❄ Cozy Winter Nights",
            (1, 8..=14) => "Winter Wonderland ★ Festive Season Continues",
            _ => "Holiday Effects Studio ❄ Winter Magic Any Day",
        }
    }
}

/// Active ambient Christmas & New Year effect preset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HolidayMode {
    #[default]
    Off,
    Festive,
    Snowfall,
    Garland,
    Fireworks,
}

impl HolidayMode {
    pub const ALL: [Self; 5] = [
        Self::Festive,
        Self::Snowfall,
        Self::Garland,
        Self::Fireworks,
        Self::Off,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Festive => "Festive All (Snow + Lights + Fireworks)",
            Self::Snowfall => "Winter Snowfall & Frost",
            Self::Garland => "Christmas Fairy-Light Garland",
            Self::Fireworks => "New Year Sky Fireworks",
            Self::Off => "Off (Classic Far Manager)",
        }
    }

    #[must_use]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Festive => "Festive All",
            Self::Snowfall => "Snowfall",
            Self::Garland => "Garland",
            Self::Fireworks => "Fireworks",
            Self::Off => "Off",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" | "none" => Some(Self::Off),
            "festive" | "all" | "christmas" | "xmas" | "1" | "on" => Some(Self::Festive),
            "snow" | "snowfall" => Some(Self::Snowfall),
            "garland" | "lights" => Some(Self::Garland),
            "fireworks" | "newyear" => Some(Self::Fireworks),
            _ => None,
        }
    }

    #[must_use]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::Off)
    }

    #[must_use]
    pub const fn has_snow(self) -> bool {
        matches!(self, Self::Festive | Self::Snowfall)
    }

    #[must_use]
    pub const fn has_garland(self) -> bool {
        matches!(self, Self::Festive | Self::Garland)
    }

    #[must_use]
    pub const fn has_fireworks(self) -> bool {
        matches!(self, Self::Festive | Self::Fireworks)
    }

    #[must_use]
    pub const fn has_winter_tint(self) -> bool {
        self.is_active()
    }
}
