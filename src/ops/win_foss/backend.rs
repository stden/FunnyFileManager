//! Purpose: Windows Registry software discovery and confirmed `winget` installation backend.

use std::io;
use std::process::Output;

use super::parse::{build_inventory, parse_uninstall_registry};
use super::parse_appx::parse_appx_packages;
use crate::models::win_foss::{InstalledApp, WingetPackageId};
use crate::ops::windows_tools::{decode_output, ensure_success};
#[cfg(windows)]
use crate::packages::{Manager, UpdatePlan};

#[cfg(windows)]
pub(super) use crate::platform::run_system;

const UNINSTALL_KEYS: &[&str] = &[
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
];

const APPX_PACKAGES_KEY: &str = r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// Queries all Uninstall registry keys and Store package registrations cleanly via `reg.exe`.
pub fn scan_with(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> Vec<InstalledApp> {
    let mut raw = Vec::new();
    for &key in UNINSTALL_KEYS {
        if let Ok(output) = run("reg.exe", &["query", key, "/s"]) {
            if output.status.success() {
                raw.extend(parse_uninstall_registry(&decode_output(&output.stdout)));
            }
        }
    }
    if let Ok(output) = run("reg.exe", &["query", APPX_PACKAGES_KEY]) {
        if output.status.success() {
            raw.extend(parse_appx_packages(&decode_output(&output.stdout)));
        }
    }
    build_inventory(raw)
}

/// Installs an open-source replacement package silently through `winget`.
pub fn install_with(
    id: WingetPackageId,
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    ensure_success(
        "winget.exe",
        &[
            "install",
            "--id",
            id.as_str(),
            "-e",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ],
        run,
    )
}

#[cfg(windows)]
pub(super) fn find_winget(plans: &[UpdatePlan]) -> io::Result<&std::path::Path> {
    plans
        .iter()
        .find(|plan| plan.manager == Manager::Winget)
        .map(|plan| plan.executable.as_path())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "winget.exe not found on PATH"))
}

#[cfg(windows)]
pub(super) fn run_winget(_program: &str, args: &[&str]) -> io::Result<Output> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    let plans = crate::packages::detect();
    let executable = find_winget(&plans)?;
    Command::new(executable)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
}
