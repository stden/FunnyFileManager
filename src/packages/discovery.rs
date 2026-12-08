//! Purpose: Finding the platform's package manager on `PATH` — never running it.

use std::path::{Path, PathBuf};

use super::{Elevation, Manager, UpdatePlan};
use crate::values::privilege::Privilege;

#[cfg(windows)]
const PLATFORM_MANAGERS: &[Manager] = &[
    Manager::Winget,
    Manager::Mise,
    Manager::Chocolatey,
    Manager::Scoop,
];
#[cfg(target_os = "macos")]
const PLATFORM_MANAGERS: &[Manager] = &[Manager::Brew];
#[cfg(not(any(windows, target_os = "macos")))]
const PLATFORM_MANAGERS: &[Manager] = &[Manager::Apt, Manager::Brew];

pub fn detect() -> Vec<UpdatePlan> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let directories: Vec<_> = std::env::split_paths(&path)
        .filter(|path| path.is_absolute())
        .collect();
    platform_plans(&directories)
}

pub(super) fn platform_plans(directories: &[PathBuf]) -> Vec<UpdatePlan> {
    let found = PLATFORM_MANAGERS
        .iter()
        .filter_map(|&manager| discover(manager, directories));
    #[cfg(not(windows))]
    let found = found.take(1);
    found.collect()
}

pub(super) fn discover(manager: Manager, directories: &[PathBuf]) -> Option<UpdatePlan> {
    let names: &[&str] = match manager {
        Manager::Winget => &["winget.exe"],
        Manager::Mise => &["mise.exe"],
        Manager::Chocolatey => &["choco.exe"],
        Manager::Scoop => &["scoop.cmd", "scoop.exe"],
        other => &[other.label()],
    };
    directories
        .iter()
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|path| executable(path))
        .map(|executable| UpdatePlan {
            manager,
            executable,
            elevation: Elevation::for_manager(
                manager,
                Privilege::from_root_flag(crate::platform::is_root()),
            ),
        })
}

fn executable(path: &Path) -> bool {
    #[cfg(windows)]
    {
        crate::platform::is_runnable_executable(path)
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let Ok(metadata) = path.metadata() else {
            return false;
        };
        let mode = metadata.permissions().mode();
        metadata.is_file() && (mode & 0o111 != 0) && (mode & 0o002 == 0)
    }
}
