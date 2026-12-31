//! Acceptance steps for Windows Performance & Power optimizations (`WinOpt`).

use cucumber::{given, then, when};

use super::BehaviorWorld;
use crate::models::win_opt::{OptimizationStatus, WinOptMode};
use crate::models::{Confirm, Overlay};
use crate::ops::win_opt;

mod fixture;
pub(super) use fixture::Fixture;

#[given(expr = "a Windows optimizations fixture in {word} mode")]
fn open_fixture(world: &mut BehaviorWorld, mode: String) {
    let elevated = match mode.as_str() {
        "admin" => true,
        "standard" => false,
        other => panic!("unknown optimization privilege mode {other}"),
    };
    let fixture = Fixture::from_raw_profile("default");
    let case = world.case();
    win_opt::open_with(&mut case.app, |id| fixture.status_for(id), elevated);
    case.paint();
    world.win_opt = Some(fixture);
}

#[given(expr = "a Windows optimizations raw probe fixture for profile {word} in {word} mode")]
fn open_raw_profile(world: &mut BehaviorWorld, profile: String, mode: String) {
    let elevated = mode == "admin";
    let fixture = Fixture::from_raw_profile(&profile);
    drop(Fixture::from_raw_profile("powercfg-fail"));
    drop(Fixture::from_raw_profile("powercfg-missing"));
    let case = world.case();
    win_opt::open_with(&mut case.app, |id| fixture.status_for(id), elevated);
    case.paint();
    world.win_opt = Some(fixture);
}

#[when("the Windows optimizations fixture refreshes statuses")]
fn refresh_fixture(world: &mut BehaviorWorld) {
    let fixture = world.win_opt.as_mut().expect("win_opt fixture");
    fixture.statuses = vec![OptimizationStatus::Optimized; fixture.statuses.len()];
    fixture::run_all_raw_mutations();
    let cloned = Fixture {
        statuses: fixture.statuses.clone(),
    };
    let case = world.case.as_mut().expect("case");
    win_opt::refresh_with(&mut case.app, |id| cloned.status_for(id));
    case.paint();
}

#[when(expr = "the Windows optimizations confirmation runs with {word} outcome")]
fn confirm_fixture(world: &mut BehaviorWorld, outcome: String) {
    let case = world.case();
    if outcome == "raw-ok" {
        win_opt::bdd_confirm_windows(&mut case.app, fixture::raw_confirm_runner(true));
    } else if outcome == "raw-err" {
        win_opt::bdd_confirm_windows(&mut case.app, fixture::raw_confirm_runner(false));
    } else {
        win_opt::confirm_with(
            &mut case.app,
            |id| fixture::apply_result(&outcome, id),
            |id| fixture::apply_result(&outcome, id),
            |_| OptimizationStatus::Optimized,
        );
    }
    case.paint();
}

#[when(expr = "I click Windows optimizations row {int}")]
fn click_row(world: &mut BehaviorWorld, row_index: u16) {
    let case = world.case();
    let body = case.app.dialog_mouse.body.expect("win_opt body");
    case.click(body.x, body.y.saturating_add(row_index));
}

#[when(expr = "I click Windows optimizations button {int}")]
fn click_button(world: &mut BehaviorWorld, button_index: usize) {
    let case = world.case();
    let &(_, x, _) = case
        .app
        .dialog_mouse
        .buttons
        .get(button_index)
        .expect("win_opt button");
    let y = case.app.dialog_mouse.buttons_y;
    case.click(x, y);
}

#[then(expr = "the Windows optimizations modal shows {string} at {word} answer")]
fn confirm_state(world: &mut BehaviorWorld, action_name: String, expected_answer: String) {
    let Overlay::WinOpt(dialog) = &world.case().app.overlay else {
        panic!("expected WinOpt overlay");
    };
    let WinOptMode::Confirm { action, answer } = dialog.mode else {
        panic!("expected WinOpt Confirm mode");
    };
    assert_eq!(action.verb(), action_name);
    let wanted = match expected_answer.as_str() {
        "Yes" => Confirm::Yes,
        "No" => Confirm::No,
        other => panic!("unknown answer {other}"),
    };
    assert_eq!(answer, wanted);
}
