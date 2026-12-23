//! Purpose: Confirmed bottleneck fix execution, rescan, and outcome reporting.

use std::io;

#[cfg(any(windows, test))]
use super::backend;
use super::{dialog_mut, dismiss_confirm};
use crate::models::win_bottlenecks::{BottleneckFinding, BottleneckId, BottleneckMode};
use crate::models::App;
use crate::status::Status;

/// Executes or dismisses the active fix confirmation using the live Windows backend.
pub fn confirm_fix(app: &mut App) {
    #[cfg(windows)]
    confirm_with_tools(app, &backend::run_system, &std::env::temp_dir(), || {
        backend::probe_all(&backend::run_system)
    });
    #[cfg(not(windows))]
    dismiss_confirm(app);
}

#[cfg(any(windows, test))]
pub(super) fn confirm_with_tools(
    app: &mut App,
    run: &impl Fn(&str, &[&str]) -> io::Result<std::process::Output>,
    temp: &std::path::Path,
    probe: impl FnMut() -> Vec<BottleneckFinding>,
) {
    confirm_fix_with(app, |id| backend::fix_one(id, temp, run), probe);
}

/// Executes or dismisses the active confirmation using injected fix and probe functions.
pub fn confirm_fix_with(
    app: &mut App,
    fix_fn: impl FnMut(BottleneckId) -> io::Result<()>,
    mut probe_fn: impl FnMut() -> Vec<BottleneckFinding>,
) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    let BottleneckMode::Confirm { answer } = dialog.mode else {
        return;
    };
    if !answer.is_yes() {
        dismiss_confirm(app);
        return;
    }
    let selected = dialog.checked_ids();
    let elevated = dialog.elevated;
    let outcome = run_fixes(&selected, fix_fn);
    let updated = probe_fn();
    dialog.set_findings(updated);
    dialog.mode = BottleneckMode::List;
    app.set_status(Status::CommandOutput(outcome_message(&outcome, elevated)));
}

struct FixOutcome {
    fixed: usize,
    failed: usize,
    failed_admin: bool,
    first_error: Option<String>,
}

fn run_fixes(
    selected: &[BottleneckId],
    mut fix_fn: impl FnMut(BottleneckId) -> io::Result<()>,
) -> FixOutcome {
    let mut outcome = FixOutcome {
        fixed: 0,
        failed: 0,
        failed_admin: false,
        first_error: None,
    };
    for &id in selected {
        match fix_fn(id) {
            Ok(()) => outcome.fixed += 1,
            Err(error) => {
                outcome.failed += 1;
                outcome.failed_admin |= id.requires_admin();
                if outcome.first_error.is_none() {
                    outcome.first_error = Some(error.to_string());
                }
            }
        }
    }
    outcome
}

fn outcome_message(outcome: &FixOutcome, elevated: bool) -> String {
    if outcome.failed == 0 {
        return format!("Fixed {} bottleneck(s)", outcome.fixed);
    }
    let hint = if outcome.failed_admin && !elevated {
        "; run as Administrator for [Admin] items"
    } else {
        ""
    };
    let detail = outcome.first_error.as_deref().unwrap_or("command failed");
    format!(
        "Fixed {}, {} failed{hint}: {detail}",
        outcome.fixed, outcome.failed
    )
}
