//! Purpose: Capture association-launcher status without sharing protocol I/O.

use crate::terminal::headless;
use std::{io, path::Path, process::Command, time::Duration};

pub(super) fn open(path: &Path) -> io::Result<()> {
    open_with(path, |command| {
        headless::run_detached(command, Duration::from_secs(30))
    })
}

pub(super) fn edit(path: &Path) -> io::Result<()> {
    edit_with(path, |command| {
        headless::run_detached(command, Duration::from_secs(30))
    })
}

fn open_with(
    path: &Path,
    run: impl FnOnce(&mut Command) -> io::Result<headless::ExternalOutcome>,
) -> io::Result<()> {
    run_with(&mut command(path), run)
}

fn edit_with(
    path: &Path,
    run: impl FnOnce(&mut Command) -> io::Result<headless::ExternalOutcome>,
) -> io::Result<()> {
    run_with(&mut edit_command(path), run)
}

fn run_with(
    command: &mut Command,
    run: impl FnOnce(&mut Command) -> io::Result<headless::ExternalOutcome>,
) -> io::Result<()> {
    let outcome = run(command)?;
    if outcome.code == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "The association launcher exited with code {}",
            outcome.code
        )))
    }
}

#[cfg(windows)]
fn edit_command(path: &Path) -> Command {
    powershell_command(path, true)
}

#[cfg(not(windows))]
fn edit_command(path: &Path) -> Command {
    super::edit::unix_command(path)
}

#[cfg(windows)]
fn command(path: &Path) -> Command {
    powershell_command(path, false)
}

/// The Windows launcher, built on every host so the tests can read it.
///
/// The path travels in the environment, never in the script: `PowerShell` also
/// ends a single-quoted string at U+2018..U+201B, so doubling `'` is not
/// enough to keep a file name from being run as code.
#[cfg(any(windows, test))]
fn powershell_command(path: &Path, edit: bool) -> Command {
    const OPEN: &str =
        "$ErrorActionPreference = 'Stop'; Start-Process -FilePath $env:FFM_OPEN_PATH";
    const EDIT: &str = "$ErrorActionPreference = 'Stop'; try { Start-Process -FilePath $env:FFM_OPEN_PATH -Verb Edit } catch { Start-Process -FilePath $env:FFM_OPEN_PATH }";
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(if edit { EDIT } else { OPEN })
        .env("FFM_OPEN_PATH", path);
    command
}

#[cfg(not(windows))]
fn command(path: &Path) -> Command {
    #[cfg(target_os = "macos")]
    const OPENER: &str = "open";
    #[cfg(not(target_os = "macos"))]
    const OPENER: &str = "xdg-open";
    let mut command = Command::new(OPENER);
    command.arg(path);
    command
}

#[cfg(test)]
mod tests;
