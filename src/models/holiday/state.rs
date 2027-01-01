//! Purpose: Runtime holiday animation state and modal selection model.

use super::{AnimationTick, CalendarDay, HolidayIntensity, HolidayMode, SeasonStatus};

const BURST_WINDOW_TICKS: u64 = 18;

/// Session state for Christmas & New Year ambient and celebratory effects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HolidayState {
    pub mode: HolidayMode,
    pub intensity: HolidayIntensity,
    pub tick: AnimationTick,
    pub burst_origin_tick: Option<AnimationTick>,
}

impl HolidayState {
    #[must_use]
    pub fn for_startup(date: CalendarDay, env_override: Option<&str>) -> Self {
        let mode = env_override
            .and_then(HolidayMode::parse)
            .unwrap_or_else(|| match date.season() {
                SeasonStatus::HolidaySeason => HolidayMode::Festive,
                SeasonStatus::OffSeason => HolidayMode::Off,
            });
        Self {
            mode,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn is_active(self) -> bool {
        self.mode.is_active()
    }

    pub fn advance_tick(&mut self) {
        self.tick = self.tick.next();
        if self.burst_origin_tick.is_some_and(|origin| {
            self.tick.get().saturating_sub(origin.get()) >= BURST_WINDOW_TICKS
        }) {
            self.burst_origin_tick = None;
        }
    }

    pub const fn trigger_burst(&mut self) {
        self.burst_origin_tick = Some(self.tick);
    }
}

/// Interactive state for the Christmas & New Year effects studio modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HolidayDialog {
    pub selected: usize,
    pub date: CalendarDay,
}

impl HolidayDialog {
    #[must_use]
    pub fn open(current: HolidayMode, date: CalendarDay) -> Self {
        let selected = HolidayMode::ALL
            .iter()
            .position(|&mode| mode == current)
            .unwrap_or(0);
        Self { selected, date }
    }

    #[must_use]
    pub fn selected_mode(&self) -> HolidayMode {
        HolidayMode::ALL
            .get(self.selected)
            .copied()
            .unwrap_or_default()
    }

    pub fn move_by(&mut self, delta: isize) -> HolidayMode {
        let len = HolidayMode::ALL.len();
        self.selected = if delta < 0 {
            self.selected.checked_sub(1).unwrap_or(len - 1)
        } else {
            (self.selected + 1) % len
        };
        self.selected_mode()
    }

    pub fn select(&mut self, index: usize) -> Option<HolidayMode> {
        let mode = HolidayMode::ALL.get(index).copied()?;
        self.selected = index;
        Some(mode)
    }
}
