//! Purpose: Particle and firework intensity levels for holiday effects.

/// Particle and firework richness level for active holiday effects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HolidayIntensity {
    Gentle,
    #[default]
    Normal,
    Blizzard,
}

impl HolidayIntensity {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Gentle => "Gentle",
            Self::Normal => "Normal",
            Self::Blizzard => "Blizzard",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "gentle" | "low" => Some(Self::Gentle),
            "normal" | "medium" => Some(Self::Normal),
            "blizzard" | "high" | "max" => Some(Self::Blizzard),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Gentle => Self::Normal,
            Self::Normal => Self::Blizzard,
            Self::Blizzard => Self::Gentle,
        }
    }

    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::Gentle => Self::Blizzard,
            Self::Normal => Self::Gentle,
            Self::Blizzard => Self::Normal,
        }
    }

    #[must_use]
    pub const fn snow_divisor(self) -> u64 {
        match self {
            Self::Gentle => 28,
            Self::Normal => 16,
            Self::Blizzard => 9,
        }
    }

    #[must_use]
    pub const fn firework_slots(self) -> usize {
        match self {
            Self::Gentle => 1,
            Self::Normal => 2,
            Self::Blizzard => 3,
        }
    }
}
