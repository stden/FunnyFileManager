//! Purpose: Confirmed `winget` installation state transitions and execution for `win_foss`.

use std::io;

#[cfg(any(windows, test))]
use super::backend;
use super::dialog_mut;
use crate::models::win_foss::{WinFossMode, WingetPackageId};
use crate::models::{App, Confirm};
use crate::status::Status;

/// Requests confirmation to install the primary FOSS replacement via `winget`.
pub fn request_install(app: &mut App) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    if matches!(dialog.mode, WinFossMode::ConfirmInstall { .. }) {
        return;
    }
    let Some(target) = dialog.selected_install_target() else {
        app.set_status(Status::CommandOutput(
            "Selected item has no automated winget OpenSource replacement".to_owned(),
        ));
        return;
    };
    dialog.mode = WinFossMode::ConfirmInstall {
        answer: Confirm::No,
        target,
    };
}

/// Toggles the focused Yes/No button in the install confirmation modal.
pub fn toggle_confirm(app: &mut App) {
    if let Some(dialog) = dialog_mut(app) {
        if let WinFossMode::ConfirmInstall { answer, .. } = &mut dialog.mode {
            *answer = answer.toggled();
        }
    }
}

/// Applies an explicit Yes/No click or hotkey inside install confirmation.
pub fn answer_confirm(app: &mut App, choice: Confirm) {
    if let Some(dialog) = dialog_mut(app) {
        if let WinFossMode::ConfirmInstall { answer, .. } = &mut dialog.mode {
            *answer = choice;
        }
    }
    confirm_install(app);
}

/// Executes or cancels the pending `winget` installation using the live runner.
pub fn confirm_install(app: &mut App) {
    #[cfg(windows)]
    confirm_with_tools(app, &backend::run_winget);
    #[cfg(not(windows))]
    confirm_install_with(app, |_| {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "winget requires Windows",
        ))
    });
}

#[cfg(any(windows, test))]
pub fn confirm_with_tools(
    app: &mut App,
    run: &impl Fn(&str, &[&str]) -> io::Result<std::process::Output>,
) {
    confirm_install_with(app, |id| backend::install_with(id, run));
}

/// Executes or cancels the pending `winget` installation with an injected installer.
pub fn confirm_install_with(
    app: &mut App,
    install: impl FnOnce(WingetPackageId) -> io::Result<()>,
) {
    let Some(dialog) = dialog_mut(app) else {
        return;
    };
    let WinFossMode::ConfirmInstall { answer, target } = &dialog.mode else {
        return;
    };
    let (answer, target) = (*answer, target.clone());
    dialog.mode = WinFossMode::List;
    match answer {
        Confirm::No => {
            app.set_status(Status::CommandOutput("Installation cancelled".to_owned()));
        }
        Confirm::Yes => {
            let status = match install(target.winget_id) {
                Ok(()) => Status::CommandOutput(format!(
                    "Installed {} ({}) via winget",
                    target.alternative_name, target.winget_id
                )),
                Err(error) => Status::Error(error.to_string()),
            };
            app.set_status(status);
        }
    }
}
