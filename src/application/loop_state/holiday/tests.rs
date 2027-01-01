//! Purpose: Unit tests for `HolidayTicker` frame pacing and idle dormancy.

use super::*;
use crate::models::HolidayMode;

fn test_app() -> App {
    App::new().expect("app")
}

#[test]
fn pump_stays_dormant_when_off_and_paces_frames_when_active() {
    let mut app = test_app();
    let mut ticker = HolidayTicker::default();
    let t0 = Instant::now();

    assert_eq!(ticker.pump(&mut app, t0), Redraw::Unchanged);
    assert_eq!(app.holiday.tick.get(), 0);

    app.holiday.mode = HolidayMode::Festive;
    assert_eq!(ticker.pump(&mut app, t0), Redraw::Needed);
    assert_eq!(app.holiday.tick.get(), 1);

    assert_eq!(
        ticker.pump(&mut app, t0 + Duration::from_millis(50)),
        Redraw::Unchanged
    );
    assert_eq!(
        ticker.pump(&mut app, t0 + Duration::from_millis(125)),
        Redraw::Needed
    );
    assert_eq!(app.holiday.tick.get(), 2);

    app.holiday.mode = HolidayMode::Off;
    assert_eq!(
        ticker.pump(&mut app, t0 + Duration::from_millis(300)),
        Redraw::Unchanged
    );
}
