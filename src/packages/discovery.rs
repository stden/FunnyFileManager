//! Purpose: Finding the platform's package manager on `PATH` — never running it.

use std::path::{Path, PathBuf};

use super::{Elevation, Manager, UpdatePlan};
use crate::values::privilege::Privilege;

#[cfg(windows)]
const PLATFORM_MANAGERS: &[Manager] = &[Manager::Mise, Manager::Chocolatey];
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
    if cfg!(windows) {
        found.collect()
    } else {
        found.take(1).collect()
    }
}

pub(super) fn discover(manager: Manager, directories: &[PathBuf]) -> Option<UpdatePlan> {
    let name = match manager {
        Manager::Mise => "mise.exe",
        Manager::Chocolatey => "choco.exe",
        other => other.label(),
    };
    directories
        .iter()
        .map(|dir| dir.join(name))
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
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = metadata.permissions().mode();
        metadata.is_file() && (mode & 0o111 != 0) && (mode & 0o002 == 0)
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}
