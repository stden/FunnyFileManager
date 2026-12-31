//! Purpose: OS-specific command construction for package managers and Windows Update.

use crate::packages::{PackageStep, UpdatePlan};
use std::{io, path::Path, process::Command};

/// Keep the native UAC adapter as an embedded Python source file.
#[cfg(any(windows, test))]
const ELEVATED_UPGRADE_SCRIPT: &str = include_str!("elevated_upgrade.py");

/// Keep the Windows Update COM runner as an embedded PowerShell script.
#[cfg(any(windows, test))]
const WINDOWS_UPDATE_SCRIPT: &str = include_str!("windows_update.ps1");

pub(super) fn step_command(step: PackageStep<'_>) -> io::Result<(Command, String)> {
    match step {
        PackageStep::Manager { plan, args } => Ok((
            command(plan, &plan.executable, args),
            plan.command_line(args),
        )),
        PackageStep::WindowsUpdate => {
            #[cfg(windows)]
            {
                Ok((
                    windows_update_command()?,
                    "Windows Update (scan, download, install)".to_owned(),
                ))
            }
            #[cfg(not(windows))]
            {
                Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Windows Update is only supported on Windows",
                ))
            }
        }
    }
}

#[cfg(unix)]
pub(super) fn command(plan: &UpdatePlan, path: &Path, args: &[&str]) -> Command {
    let mut command = match plan.elevation {
        crate::packages::Elevation::Sudo => {
            let mut command = Command::new("sudo");
            command.arg("--").arg(path);
            command
        }
        crate::packages::Elevation::CurrentUser => Command::new(path),
    };
    command.args(args);
    command
}

#[cfg(any(windows, test))]
pub(super) fn elevated_command(path: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("python.exe");
    command.args(["-I", "-X", "utf8", "-c", ELEVATED_UPGRADE_SCRIPT]);
    command.arg(path).args(args);
    command
}

#[cfg(any(windows, test))]
pub(super) fn windows_update_command() -> io::Result<Command> {
    #[cfg(windows)]
    let program =
        crate::platform::system_directory()?.join(r"WindowsPowerShell\v1.0\powershell.exe");
    #[cfg(not(windows))]
    let program = "powershell.exe";
    let mut command = Command::new(program);
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        WINDOWS_UPDATE_SCRIPT,
    ]);
    Ok(command)
}

#[cfg(windows)]
pub(super) fn command(plan: &UpdatePlan, path: &Path, args: &[&str]) -> Command {
    if plan.elevation == crate::packages::Elevation::CurrentUser {
        let mut command = Command::new(path);
        command.args(args);
        return command;
    }
    elevated_command(path, args)
}
