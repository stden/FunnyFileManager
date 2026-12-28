//! Purpose: Open, refresh, select, confirm, and execute Windows Performance & Power optimizations.

use std::io;

use crate::models::win_opt::{
    OptimizationId, OptimizationStatus, WinOptAction, WinOptDialog, WinOptField, WinOptMode,
};
use crate::models::{App, Confirm, Overlay};
use crate::status::Status;

mod apply;
#[cfg(any(windows, test))]
mod backend;
#[cfg(any(windows, test))]
mod parse;

#[cfg(test)]
pub(crate) use apply::confirm_windows as bdd_confirm_windows;
pub use apply::{confirm_selected, confirm_with};
#[cfg(test)]
pub(crate) use backend::{
    apply as bdd_apply_with_runner, probe as bdd_probe_with_runner,
    revert as bdd_revert_with_runner,
};

/// Opens the Windows Optimizations panel (probing live settings on Windows).
pub fn open(app: &mut App) -> io::Result<()> {
    #[cfg(windows)]
    {
        open_with(
            app,
            |id| backend::probe(id, backend::run_system),
            crate::platform::is_elevated(),
        );
        Ok(())
    }
    #[cfg(not(windows))]
    {
        app.set_status(Status::WindowsOnly {
            tool: "optimizations",
        });
        Ok(())
    }
}

/// Opens the panel using an injected status prober and privilege flag.
pub fn open_with(
    app: &mut App,
    mut probe: impl FnMut(OptimizationId) -> OptimizationStatus,
    elevated: bool,
) {
    let statuses = collect_statuses(&mut probe);
    let dialog = WinOptDialog::from_statuses(&statuses, elevated);
    app.set_overlay(Overlay::WinOpt(Box::new(dialog)));
}

/// Re-probes live Windows states for every row in the open panel.
pub fn refresh(app: &mut App) {
    #[cfg(windows)]
    refresh_with(app, |id| backend::probe(id, backend::run_system));
    #[cfg(not(windows))]
    let _ = app;
}

/// Re-probes all rows using an injected prober and updates the status line.
pub fn refresh_with(app: &mut App, mut probe: impl FnMut(OptimizationId) -> OptimizationStatus) {
    let statuses = collect_statuses(&mut probe);
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    dialog.set_statuses(&statuses);
    app.set_status(Status::CommandOutput(
        "Refreshed Windows optimization statuses".to_owned(),
    ));
}

/// Closes the panel without applying further changes.
pub fn cancel(app: &mut App) {
    app.close_overlay();
    app.set_status(Status::CommandOutput(
        "Windows optimizations closed".to_owned(),
    ));
}

/// Toggles the focused checklist row in place (Space).
pub fn space_checked(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, WinOptMode::Checklist) {
            dialog.toggle_focused();
        }
    }
}

/// Toggles the focused checklist row and moves focus forward (Enter on a row).
pub fn toggle_and_advance(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, WinOptMode::Checklist) {
            dialog.toggle_focused();
            dialog.advance_field(true);
        }
    }
}

/// Moves focus forward or backward within the checklist.
pub fn move_focus(app: &mut App, forward: bool) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, WinOptMode::Checklist) {
            dialog.advance_field(forward);
        }
    }
}

/// Selects all low-risk Safe-preset items and reports the count.
pub fn apply_safe_preset(app: &mut App) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    dialog.apply_safe_preset();
    let count = dialog.checked_ids().len();
    app.set_status(Status::CommandOutput(format!(
        "Safe preset selected ({count} items)"
    )));
}

/// Prompts for explicit confirmation before applying or reverting checked items.
pub fn request_action(app: &mut App, action: WinOptAction) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    if dialog.checked_ids().is_empty() {
        app.set_status(Status::CommandOutput(
            "No optimizations selected".to_owned(),
        ));
        return;
    }
    dialog.mode = WinOptMode::Confirm {
        action,
        answer: Confirm::No,
    };
}

/// Toggles Yes/No focus inside the confirmation prompt.
pub fn toggle_confirm(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if let WinOptMode::Confirm { answer, .. } = &mut dialog.mode {
            *answer = answer.toggled();
        }
    }
}

/// Cancels the confirmation prompt and returns to the checklist.
pub fn dismiss_confirm(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        dialog.mode = WinOptMode::Checklist;
    }
}

/// Sets the confirmation answer and activates it immediately.
pub fn answer_confirm(app: &mut App, choice: Confirm) {
    if let Some(dialog) = dialog_mut(app) {
        if let WinOptMode::Confirm { answer, .. } = &mut dialog.mode {
            *answer = choice;
        }
    }
    confirm_selected(app);
}

/// Current mode and focused field when the Windows Optimizations overlay is active.
#[must_use]
pub fn current_state(app: &App) -> Option<(WinOptMode, WinOptField)> {
    let Overlay::WinOpt(dialog) = &app.overlay else {
        return None;
    };
    Some((dialog.mode, dialog.field))
}

fn collect_statuses(
    probe: &mut impl FnMut(OptimizationId) -> OptimizationStatus,
) -> Vec<OptimizationStatus> {
    OptimizationId::ALL.iter().map(|&id| probe(id)).collect()
}

const fn dialog_mut(app: &mut App) -> Option<&mut WinOptDialog> {
    let Overlay::WinOpt(dialog) = &mut app.overlay else {
        return None;
    };
    Some(dialog)
}

#[cfg(test)]
mod tests;
