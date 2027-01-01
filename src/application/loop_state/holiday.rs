//! Purpose: Frame-paced animation ticker driving live Christmas & New Year visuals.

use std::time::{Duration, Instant};

use crate::application::Redraw;
use crate::models::{App, Overlay};

#[cfg(test)]
mod tests;

const FRAME_INTERVAL: Duration = Duration::from_millis(120);

#[derive(Debug, Default)]
pub(in crate::application) struct HolidayTicker {
    last_frame: Option<Instant>,
}

impl HolidayTicker {
    pub(in crate::application) fn pump(&mut self, app: &mut App, now: Instant) -> Redraw {
        let visible = app.holiday.is_active() || matches!(app.overlay, Overlay::Holiday(_));
        if !visible {
            self.last_frame = None;
            return Redraw::Unchanged;
        }
        if self
            .last_frame
            .is_some_and(|prev| now.saturating_duration_since(prev) < FRAME_INTERVAL)
        {
            return Redraw::Unchanged;
        }
        self.last_frame = Some(now);
        app.holiday.advance_tick();
        Redraw::Needed
    }
}
