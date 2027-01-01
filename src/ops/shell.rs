//! Shell command execution.

use std::process::Output;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use std::{io, path::Path};

use crate::command::ShellCommand;
use crate::terminal::cancel_requested;

#[cfg(windows)]
mod console;
mod error;
mod headless;
mod pipes;
mod spawn;

pub(super) use error::ShellError;
use pipes::drain;
pub(super) use pipes::{collect_until, drain_echoing};
use spawn::{detach_shell_tree, kill_shell_tree, spawn_shell};

/// Start an interactive shell without waiting for it or sharing the TUI's I/O.
pub(super) fn spawn_console(command: &ShellCommand, current_dir: &Path) -> io::Result<()> {
    if crate::terminal::headless::installed() {
        return headless::run(command.as_str(), current_dir, None)
            .map(drop)
            .map_err(io::Error::other);
    }
    #[cfg(windows)]
    {
        console::spawn(command, current_dir).map(drop)
    }
    #[cfg(not(windows))]
    {
        let _ = (command, current_dir);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "separate consoles are only supported on Windows",
        ))
    }
}

/// Per-command budget for Apply and the default for unattended shell fallback.
const SHELL_TIMEOUT: Duration = Duration::from_secs(10);

/// Interactive commands can be cancelled from the keyboard. Keep unattended
/// waits short unless the user explicitly configured the timeout.
pub(super) fn command_timeout(settings: &crate::models::settings::Settings) -> Duration {
    let page = crate::command::language::SettingsPage::PluginManager;
    if crate::terminal::headless::installed() && !settings.values().contains_key(&page) {
        return SHELL_TIMEOUT;
    }
    settings
        .get(page)
        .parse()
        .map_or(SHELL_TIMEOUT, Duration::from_secs)
}

/// How often the wait loop looks at the child and at the keyboard.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Maximum time to collect each pipe once the shell has exited.
pub(super) const DRAIN_GRACE: Duration = Duration::from_millis(200);

#[cfg(any(test, windows))]
pub const fn windows_shell_args(command: &str) -> [&str; 3] {
    ["/D", "/C", command]
}

pub fn run_shell_command(command: &str, current_dir: &Path) -> Result<Output, ShellError> {
    run_shell_command_with_timeout(command, current_dir, SHELL_TIMEOUT)
}

/// Run `command` through the platform shell, giving up after `timeout` or as
/// soon as the user presses Esc / Ctrl+C.
pub fn run_shell_command_with_timeout(
    command: &str,
    current_dir: &Path,
    timeout: Duration,
) -> Result<Output, ShellError> {
    if crate::terminal::headless::installed() {
        return headless::run(command, current_dir, Some(timeout));
    }
    run_until(command, current_dir, timeout, cancel_requested)
}

/// [`run_shell_command_with_timeout`], asking `cancel_requested` rather than
/// the keyboard whether the user wants it stopped.
fn run_until(
    command: &str,
    current_dir: &Path,
    timeout: Duration,
    mut cancel_requested: impl FnMut() -> bool,
) -> Result<Output, ShellError> {
    let _perf_pause = crate::performance::pause();
    let mut child = spawn_shell(command, current_dir)
        .map_err(|error| ShellError::launching_in(current_dir, error))?;
    // Drain both pipes on their own threads: a child that fills the pipe buffer
    // (64 KiB on Linux) would block on write and look exactly like a hang.
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());

    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(ShellError::Launch)? {
            detach_shell_tree(&child);
            break status;
        }
        if let Some(reason) = stop_reason(deadline, timeout, &mut cancel_requested) {
            // Killing the whole group closes the pipe write ends the
            // grandchildren inherited, so the readers below reach EOF and end
            // on their own instead of blocking for the rest of their lifetime.
            kill_shell_tree(&mut child);
            return Err(reason);
        }
        std::thread::sleep(POLL_INTERVAL);
    };

    let (stdout, stderr) = collect_after_exit(&stdout, &stderr);
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

/// A background process can keep either pipe open. Give each stream its own
/// short grace period so waiting for stdout cannot drop already queued stderr.
fn collect_after_exit(
    stdout: &Receiver<Vec<u8>>,
    stderr: &Receiver<Vec<u8>>,
) -> (Vec<u8>, Vec<u8>) {
    let out = collect_until(stdout, Instant::now() + DRAIN_GRACE);
    let err = collect_until(stderr, Instant::now() + DRAIN_GRACE);
    (out, err)
}

/// Why a still-running command has to be stopped now, if it has to.
///
/// Two reasons, kept apart: a user who pressed Esc one second in must not be
/// told the command ran out of time.
fn stop_reason(
    deadline: Instant,
    timeout: Duration,
    cancel_requested: &mut impl FnMut() -> bool,
) -> Option<ShellError> {
    if Instant::now() >= deadline {
        return Some(ShellError::TimedOut(timeout));
    }
    cancel_requested().then_some(ShellError::Cancelled)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_outcomes;
