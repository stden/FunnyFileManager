//! Acceptance steps for the Windows `OpenSource` Alternatives Advisor (`WinFoss`).

use std::fs;

use cucumber::{given, then, when};

use super::BehaviorWorld;
use crate::models::win_foss::WinFossMode;
use crate::models::{Confirm, Overlay};
use crate::ops::win_foss;

mod fixture;
pub(super) use fixture::Fixture;

#[given("a Windows OpenSource advisor fixture inventory")]
fn open_fixture(world: &mut BehaviorWorld) {
    let case = world.case();
    win_foss::open_with(&mut case.app, fixture::scan_fixture_inventory());
    case.paint();
    world.win_foss = Some(Fixture);
}

#[when("the Windows OpenSource advisor rescans an empty inventory")]
fn rescan_empty(world: &mut BehaviorWorld) {
    let case = world.case();
    win_foss::rescan_with(&mut case.app, Vec::new);
    case.paint();
}

#[when("the Windows OpenSource advisor rescans with the fixture scanner")]
fn rescan_fixture(world: &mut BehaviorWorld) {
    let case = world.case();
    win_foss::rescan_with(&mut case.app, fixture::scan_fixture_inventory);
    case.paint();
}

#[when(expr = "the Windows OpenSource confirmation installs with {word} outcome")]
fn confirm_install_fixture(world: &mut BehaviorWorld, outcome: String) {
    let case = world.case();
    if outcome == "tools-ok" {
        win_foss::bdd_confirm_with_tools(&mut case.app, &fixture::fake_winget_runner(true));
    } else if outcome == "tools-error" {
        win_foss::bdd_confirm_with_tools(&mut case.app, &fixture::fake_winget_runner(false));
    } else {
        win_foss::confirm_install_with(&mut case.app, |id| {
            fixture::install_outcome_via_tools(&outcome, id)
        });
    }
    case.paint();
}

#[when(expr = "I click Windows OpenSource row {int}")]
fn click_row(world: &mut BehaviorWorld, row_index: u16) {
    let case = world.case();
    let body = case.app.dialog_mouse.body.expect("win_foss body");
    case.click(body.x, body.y.saturating_add(row_index));
}

#[when(expr = "I click Windows OpenSource button {int}")]
fn click_button(world: &mut BehaviorWorld, button_index: usize) {
    let case = world.case();
    let &(_, x, _) = case
        .app
        .dialog_mouse
        .buttons
        .get(button_index)
        .expect("win_foss button");
    let y = case.app.dialog_mouse.buttons_y;
    case.click(x, y);
}

#[then(expr = "the Windows OpenSource screen mode is {word} with filter {word}")]
fn screen_mode_and_filter(
    world: &mut BehaviorWorld,
    expected_mode: String,
    expected_filter: String,
) {
    let Overlay::WinFoss(dialog) = &world.case().app.overlay else {
        panic!("expected WinFoss overlay");
    };
    let actual_mode = match dialog.mode {
        WinFossMode::List => "List",
        WinFossMode::Detail => "Detail",
        WinFossMode::ConfirmInstall { .. } => "ConfirmInstall",
    };
    assert_eq!(actual_mode, expected_mode);
    assert_eq!(dialog.filter.label(), expected_filter);
}

#[then(expr = "the Windows OpenSource install confirmation is at {word} answer")]
fn install_confirm_answer(world: &mut BehaviorWorld, expected_answer: String) {
    let Overlay::WinFoss(dialog) = &world.case().app.overlay else {
        panic!("expected WinFoss overlay");
    };
    let WinFossMode::ConfirmInstall { answer, .. } = dialog.mode else {
        panic!("expected WinFoss ConfirmInstall mode");
    };
    let wanted = match expected_answer.as_str() {
        "Yes" => Confirm::Yes,
        "No" => Confirm::No,
        other => panic!("unknown confirm answer {other}"),
    };
    assert_eq!(answer, wanted);
}

#[then(expr = "the active panel contains an exported markdown file matching {string}")]
fn active_panel_report_contains(world: &mut BehaviorWorld, expected: String) {
    let panel_dir = &world.case().app.get_active_panel_ref().path;
    let report = panel_dir.join("windows-opensource-alternatives.md");
    let content = fs::read_to_string(&report)
        .unwrap_or_else(|err| panic!("missing exported report {}: {err}", report.display()));
    assert!(
        content.contains(&expected),
        "missing {expected:?} in exported report:\n{content}"
    );
}
