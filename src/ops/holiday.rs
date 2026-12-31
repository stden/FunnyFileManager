//! Purpose: Apply and toggle Christmas & New Year effect modes, intensities, and studio modal.

use crate::command::HolidayCommand;
use crate::models::{
    App, CalendarDay, HolidayDialog, HolidayIntensity, HolidayMode, HolidayState, Overlay,
};
use crate::status::Status;

#[cfg(test)]
mod tests;

fn current_day() -> CalendarDay {
    let (month, day) = crate::clock::local_month_day();
    CalendarDay::new(month, day)
}

/// Initialize holiday effects for a live session based on local date or `FFM_HOLIDAY`.
pub fn init_live(app: &mut App) {
    let env_override = std::env::var("FFM_HOLIDAY").ok();
    init_with_env(app, current_day(), env_override.as_deref());
}

pub fn init_with_env(app: &mut App, date: CalendarDay, env_override: Option<&str>) {
    app.holiday = HolidayState::for_startup(date, env_override);
    if app.holiday.mode.has_fireworks() {
        app.holiday.trigger_burst();
    }
}

/// Open the interactive Christmas & New Year effects studio modal.
pub fn open(app: &mut App) {
    if !app.holiday.is_active() {
        app.holiday.mode = HolidayMode::Festive;
        app.holiday.trigger_burst();
    }
    let dialog = HolidayDialog::open(app.holiday.mode, current_day());
    app.set_overlay(Overlay::Holiday(Box::new(dialog)));
}

/// Dispatch a parsed `:holiday`, `:christmas`, `:newyear`, or `:snow` command.
pub fn execute(app: &mut App, command: HolidayCommand) {
    match command {
        HolidayCommand::Open => open(app),
        HolidayCommand::SetMode(mode) => set_mode(app, mode),
        HolidayCommand::SetIntensity(intensity) => set_intensity(app, intensity),
        HolidayCommand::Toggle => {
            let next = if app.holiday.is_active() {
                HolidayMode::Off
            } else {
                HolidayMode::Festive
            };
            set_mode(app, next);
        }
        HolidayCommand::Burst => launch_burst(app),
    }
}

fn set_intensity(app: &mut App, intensity: HolidayIntensity) {
    app.holiday.intensity = intensity;
    if !app.holiday.is_active() {
        app.holiday.mode = HolidayMode::Festive;
    }
    app.set_status(Status::CommandOutput(format!(
        "Holiday intensity: {} ({})",
        intensity.label(),
        app.holiday.mode.short_label()
    )));
}

fn launch_burst(app: &mut App) {
    if !app.holiday.is_active() {
        app.holiday.mode = HolidayMode::Fireworks;
    } else if !app.holiday.mode.has_fireworks() {
        app.holiday.mode = HolidayMode::Festive;
    }
    app.holiday.trigger_burst();
    app.set_status(Status::CommandOutput(
        "Happy New Year! Sky fireworks launched".to_owned(),
    ));
}

fn set_mode(app: &mut App, mode: HolidayMode) {
    app.holiday.mode = mode;
    if mode.has_fireworks() {
        app.holiday.trigger_burst();
    }
    app.set_status(Status::CommandOutput(format!(
        "Holiday effects: {}",
        mode.label()
    )));
}
