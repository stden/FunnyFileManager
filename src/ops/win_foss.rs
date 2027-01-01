//! Purpose: Open, rescan, filter, inspect, export, and install FOSS replacements on Windows.

#[cfg(any(windows, test))]
mod backend;
mod install;
#[cfg(any(windows, test))]
mod parse;
#[cfg(any(windows, test))]
mod parse_appx;
mod report;

use crate::models::win_foss::{InstalledApp, WinFossDialog, WinFossMode};
use crate::models::{App, Overlay, RowMotion};
use crate::status::Status;

#[cfg(test)]
pub(crate) use backend::{install_with as bdd_install_with, scan_with as bdd_scan_with};
#[cfg(test)]
pub(crate) use install::confirm_with_tools as bdd_confirm_with_tools;
pub use install::{
    answer_confirm, confirm_install, confirm_install_with, request_install, toggle_confirm,
};
pub use report::format_markdown;

/// Opens the Windows open-source alternatives advisor, scanning installed apps on Windows.
pub fn open(app: &mut App) {
    #[cfg(windows)]
    open_with(app, backend::scan_with(&backend::run_system));
    #[cfg(not(windows))]
    app.set_status(Status::WindowsOnly { tool: "opensource" });
}

/// Opens the dialog from pre-scanned application records (tests and injected backends).
pub fn open_with(app: &mut App, apps: Vec<InstalledApp>) {
    let dialog = WinFossDialog::from_apps(apps);
    app.set_status(Status::CommandOutput(dialog.summary.clone()));
    app.set_overlay(Overlay::WinFoss(Box::new(dialog)));
}

/// Re-scans live Windows installed software for the active dialog.
pub fn rescan(app: &mut App) {
    #[cfg(windows)]
    rescan_with(app, || backend::scan_with(&backend::run_system));
    #[cfg(not(windows))]
    let _ = app;
}

/// Re-scans the active dialog using an injected inventory provider.
pub fn rescan_with(app: &mut App, scan: impl FnOnce() -> Vec<InstalledApp>) {
    let apps = scan();
    let summary = {
        let Some(dialog) = dialog_mut(app) else {
            return;
        };
        dialog.set_apps(apps);
        dialog.summary.clone()
    };
    app.set_status(Status::CommandOutput(summary));
}

/// Closes the Windows open-source alternatives overlay.
pub fn close(app: &mut App) {
    app.close_overlay();
    app.set_status(Status::CommandOutput(
        "Windows OpenSource advisor closed".to_owned(),
    ));
}

/// Moves the list cursor vertically within the active filter view.
pub fn move_cursor(app: &mut App, motion: RowMotion) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, WinFossMode::List) {
            dialog.move_cursor(motion);
        }
    }
}

/// Cycles between `Replaceable`, `OpenSource`, and `All` filters.
pub fn cycle_filter(app: &mut App) {
    let label = {
        let Some(dialog) = dialog_mut(app) else {
            return;
        };
        if !matches!(dialog.mode, WinFossMode::List) {
            return;
        }
        dialog.cycle_filter();
        dialog.filter.label()
    };
    app.set_status(Status::CommandOutput(format!("Filter: {label}")));
}

/// Opens the detail screen for the currently highlighted application.
pub fn open_detail(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if matches!(dialog.mode, WinFossMode::List) && dialog.selected_app().is_some() {
            dialog.mode = WinFossMode::Detail;
        }
    }
}

/// Returns from Detail or confirmation back to the main list screen.
pub fn back_to_list(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        dialog.mode = WinFossMode::List;
    }
}

/// Exports the full scanned software and open-source alternatives report as Markdown.
pub fn export_report(app: &mut App) {
    let Some(apps) = dialog_ref(app).map(|dialog| dialog.apps.clone()) else {
        return;
    };
    match report::export_to_panel(app, &apps) {
        Ok(path) => app.set_status(Status::CommandOutput(format!(
            "Saved OpenSource report to {}",
            path.display()
        ))),
        Err(error) => app.set_status(Status::Error(error.to_string())),
    }
}

/// Returns active mode when `Overlay::WinFoss` is open.
#[must_use]
pub fn current_mode(app: &App) -> Option<WinFossMode> {
    dialog_ref(app).map(|dialog| dialog.mode.clone())
}

const fn dialog_ref(app: &App) -> Option<&WinFossDialog> {
    let Overlay::WinFoss(dialog) = &app.overlay else {
        return None;
    };
    Some(dialog)
}

const fn dialog_mut(app: &mut App) -> Option<&mut WinFossDialog> {
    let Overlay::WinFoss(dialog) = &mut app.overlay else {
        return None;
    };
    Some(dialog)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_parse;
