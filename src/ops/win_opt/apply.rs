//! Purpose: Confirmed batch apply/revert execution and outcome formatting.

use std::io;

#[cfg(any(windows, test))]
use super::backend;
use super::{collect_statuses, dialog_mut, dismiss_confirm};
use crate::models::win_opt::{OptimizationId, OptimizationStatus, WinOptAction, WinOptMode};
use crate::models::App;
use crate::status::Status;

/// Executes or dismisses the active confirmation using the real Windows backend.
pub fn confirm_selected(app: &mut App) {
    #[cfg(windows)]
    confirm_windows(app, backend::run_system);
    #[cfg(not(windows))]
    dismiss_confirm(app);
}

#[cfg(any(windows, test))]
pub fn confirm_windows(
    app: &mut App,
    run: impl Fn(&str, &[&str]) -> io::Result<std::process::Output>,
) {
    confirm_with(
        app,
        |id| backend::apply(id, &run),
        |id| backend::revert(id, &run),
        |id| backend::probe(id, &run),
    );
}

/// Executes or dismisses the active confirmation using injected backends.
pub fn confirm_with(
    app: &mut App,
    apply_fn: impl FnMut(OptimizationId) -> io::Result<()>,
    revert_fn: impl FnMut(OptimizationId) -> io::Result<()>,
    mut probe_fn: impl FnMut(OptimizationId) -> OptimizationStatus,
) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    let WinOptMode::Confirm { action, answer } = dialog.mode else {
        return;
    };
    if !answer.is_yes() {
        dismiss_confirm(app);
        return;
    }
    let selected = dialog.checked_ids();
    let elevated = dialog.elevated;
    let outcome = run_batch(&selected, action, apply_fn, revert_fn);
    let statuses = collect_statuses(&mut probe_fn);
    dialog.set_statuses(&statuses);
    dialog.mode = WinOptMode::Checklist;
    app.set_status(Status::CommandOutput(outcome_message(
        action, &outcome, elevated,
    )));
}

struct BatchOutcome {
    succeeded: usize,
    failed: usize,
    failed_admin: bool,
    first_error: Option<String>,
}

fn run_batch(
    selected: &[OptimizationId],
    action: WinOptAction,
    mut apply_fn: impl FnMut(OptimizationId) -> io::Result<()>,
    mut revert_fn: impl FnMut(OptimizationId) -> io::Result<()>,
) -> BatchOutcome {
    let mut outcome = BatchOutcome {
        succeeded: 0,
        failed: 0,
        failed_admin: false,
        first_error: None,
    };
    for &id in selected {
        let result = match action {
            WinOptAction::Apply => apply_fn(id),
            WinOptAction::Revert => revert_fn(id),
        };
        record_item(&mut outcome, id, result);
    }
    outcome
}

fn record_item(outcome: &mut BatchOutcome, id: OptimizationId, result: io::Result<()>) {
    match result {
        Ok(()) => outcome.succeeded += 1,
        Err(error) => {
            outcome.failed += 1;
            outcome.failed_admin |= id.requires_admin();
            if outcome.first_error.is_none() {
                outcome.first_error = Some(error.to_string());
            }
        }
    }
}

fn outcome_message(action: WinOptAction, outcome: &BatchOutcome, elevated: bool) -> String {
    let verb = match action {
        WinOptAction::Apply => "Applied",
        WinOptAction::Revert => "Reverted",
    };
    if outcome.failed == 0 {
        return format!("{verb} {} optimization(s)", outcome.succeeded);
    }
    let hint = if outcome.failed_admin && !elevated {
        "; run as Administrator for [Admin] items"
    } else {
        ""
    };
    let detail = outcome.first_error.as_deref().unwrap_or("command failed");
    format!(
        "{verb} {}, {} failed{hint}: {detail}",
        outcome.succeeded, outcome.failed
    )
}
