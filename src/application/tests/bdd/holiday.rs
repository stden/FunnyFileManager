//! Acceptance steps for Christmas & New Year ambient effects, commands, ticker, and studio modal.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use crossterm::event::Event;
use cucumber::{given, then, when};

use super::common::open_command_row;
use super::BehaviorWorld;
use crate::application::input::EventSource;
use crate::menu::MenuCommand;
use crate::models::{CalendarDay, HolidayDialog, Overlay};
use crate::ops::holiday;
use crate::wsl::SystemWslBackend;

struct HolidayPulseSource {
    polls: u8,
}

impl EventSource for HolidayPulseSource {
    fn read(&mut self) -> io::Result<Option<Event>> {
        self.polls += 1;
        match self.polls {
            1 | 2 => Ok(None),
            3 => {
                std::thread::sleep(Duration::from_millis(135));
                Ok(None)
            }
            _ => Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "holiday pulse complete",
            )),
        }
    }

    fn try_read(&mut self) -> io::Result<Option<Event>> {
        Ok(None)
    }
}

#[given(expr = "holiday startup runs for month {int} day {int} with override {string}")]
fn startup_with_override(world: &mut BehaviorWorld, month: u8, day: u8, env_override: String) {
    let case = world.case();
    let value = (!env_override.is_empty()).then_some(env_override.as_str());
    holiday::init_with_env(&mut case.app, CalendarDay::new(month, day), value);
    case.paint();
}

#[given("holiday live startup initializes")]
fn live_startup(world: &mut BehaviorWorld) {
    let case = world.case();
    holiday::init_live(&mut case.app);
    case.paint();
}

#[when("I open holiday studio from the F9 menu")]
fn open_from_menu(world: &mut BehaviorWorld) {
    let case = world.case();
    open_command_row(case, MenuCommand::HolidayEffects);
    assert!(matches!(case.app.overlay, Overlay::Holiday(_)));
}

#[when(expr = "holiday studio opens with calendar date month {int} day {int}")]
fn open_for_calendar_date(world: &mut BehaviorWorld, month: u8, day: u8) {
    let case = world.case();
    let dialog = HolidayDialog::open(case.app.holiday.mode, CalendarDay::new(month, day));
    case.app.set_overlay(Overlay::Holiday(Box::new(dialog)));
    case.paint();
}

#[when(expr = "I click holiday studio row {int}")]
fn click_studio_row(world: &mut BehaviorWorld, row_index: u16) {
    let case = world.case();
    let body = case.app.dialog_mouse.body.expect("holiday studio body");
    case.click(body.x, body.y.saturating_add(row_index));
}

#[when(expr = "I click holiday studio button {int}")]
fn click_studio_button(world: &mut BehaviorWorld, button_index: usize) {
    let case = world.case();
    let &(_, x, _) = case
        .app
        .dialog_mouse
        .buttons
        .get(button_index)
        .expect("holiday studio button");
    let y = case.app.dialog_mouse.buttons_y;
    case.click(x, y);
}

#[when(expr = "I advance holiday animation by {int} ticks")]
fn advance_ticks(world: &mut BehaviorWorld, ticks: usize) {
    let case = world.case();
    for _ in 0..ticks {
        case.app.holiday.advance_tick();
    }
    case.paint();
}

#[when("live holiday animation ticks through the event loop")]
fn live_event_loop_ticks(world: &mut BehaviorWorld) {
    let case = world.case();
    let start_tick = case.app.holiday.tick.get();
    let result = crate::application::run_loop(
        &mut case.terminal,
        &mut case.app,
        HolidayPulseSource { polls: 0 },
        Arc::new(SystemWslBackend),
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
    assert!(case.app.holiday.tick.get() >= start_tick + 2);
    case.paint();
}

#[then(expr = "the active holiday mode is {string} with intensity {string}")]
fn mode_and_intensity(world: &mut BehaviorWorld, mode: String, intensity: String) {
    let holiday_state = &world.case().app.holiday;
    assert_eq!(holiday_state.mode.short_label(), mode);
    assert_eq!(holiday_state.intensity.label(), intensity);
}

#[then("a holiday firework burst is active")]
fn firework_burst_active(world: &mut BehaviorWorld) {
    assert!(world.case().app.holiday.burst_origin_tick.is_some());
}

#[then("no holiday firework burst is active")]
fn firework_burst_inactive(world: &mut BehaviorWorld) {
    assert!(world.case().app.holiday.burst_origin_tick.is_none());
}

#[then("the holiday studio dialog is open")]
fn studio_open(world: &mut BehaviorWorld) {
    assert!(matches!(world.case().app.overlay, Overlay::Holiday(_)));
}
