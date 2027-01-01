//! Purpose: Open, rescan, select, confirm, and fix Windows performance bottlenecks.

use std::io;

#[cfg(windows)]
use crate::models::win_bottlenecks::BottleneckWork as Work;
use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckFinding, BottleneckMode, Elevation, FocusDirection,
    WinBottlenecksDialog,
};
use crate::models::{App, Confirm, Overlay};
use crate::status::Status;

mod apply;
#[cfg(any(windows, test))]
mod backend;
#[cfg(windows)]
mod backend_probes;
#[cfg(windows)]
mod jobs;
#[cfg(windows)]
pub(crate) use jobs::Jobs;
#[cfg(any(windows, test))]
mod parse;
#[cfg(any(windows, test))]
mod parse_helpers;
#[cfg(any(windows, test))]
mod temp_clean;
#[cfg(any(windows, test))]
mod types;

pub use apply::{confirm_fix, confirm_fix_with};

/// Opens the Windows Performance Bottlenecks scanner (probing live host metrics on Windows).
pub fn open(app: &mut App) -> io::Result<()> {
    #[cfg(windows)]
    {
        open_with(
            app,
            Vec::new(),
            Elevation::from_elevated(crate::platform::is_elevated()),
        );
        jobs::queue(app, Work::Scan);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        app.set_status(Status::WindowsOnly {
            tool: "bottlenecks",
        });
        Ok(())
    }
}

/// Opens the bottleneck panel with pre-collected findings and privilege state.
pub fn open_with(app: &mut App, findings: Vec<BottleneckFinding>, elevation: Elevation) {
    let dialog = WinBottlenecksDialog::from_findings(findings, elevation);
    app.set_status(Status::CommandOutput(dialog.summary.clone()));
    app.set_overlay(Overlay::WinBottlenecks(Box::new(dialog)));
}

/// Re-scans live Windows bottlenecks for the open dialog.
pub fn rescan(app: &mut App) {
    #[cfg(windows)]
    if matches!(current_state(app), Some((BottleneckMode::List, _))) {
        jobs::queue(app, Work::Rescan);
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// Re-scans bottleneck findings using an injected prober and updates status.
pub fn rescan_with(app: &mut App, mut probe: impl FnMut() -> Vec<BottleneckFinding>) {
    let findings = probe();
    let summary = {
        let Some(dialog) = dialog_mut(app) else {
            return;
        };
        dialog.set_findings(findings);
        dialog.summary.clone()
    };
    app.set_status(Status::CommandOutput(summary));
}

/// Closes the bottleneck overlay.
pub fn cancel(app: &mut App) {
    app.close_overlay();
    app.set_status(Status::CommandOutput(
        "Windows bottleneck scanner closed".to_owned(),
    ));
}

/// Toggles the focused bottleneck row checkbox in place.
pub fn space_checked(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, BottleneckMode::List) {
            dialog.toggle_focused();
        }
    }
}

/// Toggles the focused bottleneck row and advances focus (Enter on a row).
pub fn toggle_and_advance(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, BottleneckMode::List) {
            dialog.toggle_focused();
            dialog.advance_field(FocusDirection::Forward);
        }
    }
}

/// Moves focus forward or backward within the bottleneck list.
pub fn move_focus(app: &mut App, direction: FocusDirection) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, BottleneckMode::List) {
            dialog.advance_field(direction);
        }
    }
}

/// Checks every Critical/Warning finding in the list.
pub fn select_issues(app: &mut App) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    dialog.select_all_issues();
    let count = dialog.checked_ids().len();
    app.set_status(Status::CommandOutput(format!(
        "Selected {count} bottleneck(s) to fix"
    )));
}

/// Opens the confirmation screen for fixing all checked bottlenecks.
pub fn request_fix(app: &mut App) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    if dialog.mode != BottleneckMode::List {
        return;
    }
    if dialog.checked_ids().is_empty() {
        app.set_status(Status::CommandOutput("No bottlenecks selected".to_owned()));
        return;
    }
    dialog.mode = BottleneckMode::Confirm {
        answer: Confirm::No,
    };
}

/// Toggles Yes/No focus inside the confirmation modal.
pub fn toggle_confirm(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if let BottleneckMode::Confirm { answer } = &mut dialog.mode {
            *answer = answer.toggled();
        }
    }
}

/// Dismisses the confirmation modal without applying fixes.
pub fn dismiss_confirm(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, BottleneckMode::Confirm { .. }) {
            dialog.mode = BottleneckMode::List;
        }
    }
}

/// Sets the confirmation answer and executes/cancels immediately.
pub fn answer_confirm(app: &mut App, choice: Confirm) {
    if let Some(dialog) = dialog_mut(app) {
        if let BottleneckMode::Confirm { answer } = &mut dialog.mode {
            *answer = choice;
        }
    }
    confirm_fix(app);
}

/// Returns active mode and focused field if `Overlay::WinBottlenecks` is open.
#[must_use]
pub fn current_state(app: &App) -> Option<(BottleneckMode, BottleneckField)> {
    let Overlay::WinBottlenecks(dialog) = &app.overlay else {
        return None;
    };
    Some((dialog.mode, dialog.field))
}

const fn dialog_mut(app: &mut App) -> Option<&mut WinBottlenecksDialog> {
    let Overlay::WinBottlenecks(dialog) = &mut app.overlay else {
        return None;
    };
    Some(dialog)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_parse;
