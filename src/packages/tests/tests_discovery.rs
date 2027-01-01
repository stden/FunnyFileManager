//! Purpose: Discovery — which manager is found on `PATH`, and when it goes through sudo.

use tempfile::TempDir;

use super::super::discovery::discover;
use super::*;

#[test]
fn discovery_requires_an_executable_for_the_requested_manager() {
    let temp = TempDir::new().expect("tempdir");
    let brew = temp.path().join("brew");
    std::fs::write(&brew, b"fixture").expect("file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&brew, std::fs::Permissions::from_mode(0o700))
            .expect("executable");
    }
    let plan = discover(Manager::Brew, &[temp.path().to_owned()]).expect("brew");
    assert_eq!(plan.manager, Manager::Brew);
    assert_eq!(plan.description(), "brew update && brew upgrade");
    #[cfg(unix)]
    assert_eq!(
        discovery::platform_plans(&[temp.path().into()])
            .first()
            .map(|plan| plan.manager),
        Some(Manager::Brew)
    );
    assert!(discover(Manager::Chocolatey, &[temp.path().to_owned()]).is_none());
    assert!(discover(Manager::Mise, &[temp.path().to_owned()]).is_none());
}

/// Discovery decides the elevation, so the dialog can show it before anything
/// runs; managers other than apt-get never go through sudo.
#[test]
fn discovery_never_puts_sudo_in_front_of_homebrew() {
    let temp = TempDir::new().expect("tempdir");
    let brew = temp.path().join("brew");
    std::fs::write(&brew, b"fixture").expect("file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&brew, std::fs::Permissions::from_mode(0o700))
            .expect("executable");
    }
    let plan = discover(Manager::Brew, &[temp.path().to_owned()]).expect("brew");
    assert_eq!(plan.elevation, Elevation::CurrentUser);
}

/// Only apt-get run by an ordinary user needs sudo: root already has the
/// rights, and brew and choco ask for elevation themselves.
#[cfg(unix)]
#[test]
fn only_apt_run_by_a_user_goes_through_sudo() {
    use crate::prompt::Privilege;

    assert_eq!(
        Elevation::for_manager(Manager::Apt, Privilege::User),
        Elevation::Sudo
    );
    for (manager, privilege) in [
        (Manager::Apt, Privilege::Root),
        (Manager::Brew, Privilege::User),
        (Manager::Brew, Privilege::Root),
        (Manager::Chocolatey, Privilege::User),
    ] {
        assert_eq!(
            Elevation::for_manager(manager, privilege),
            Elevation::CurrentUser,
            "{manager:?} as {privilege:?}"
        );
    }
}

#[cfg(windows)]
#[test]
fn windows_discovers_the_installed_subset_without_running_it() -> io::Result<()> {
    use super::super::discovery::platform_plans;
    let temp = TempDir::new()?;
    let dirs = [temp.path().to_owned()];
    assert!(platform_plans(&dirs).is_empty());
    std::fs::write(temp.path().join("choco.exe"), b"fixture")?;
    assert_eq!(platform_plans(&dirs)[0].manager, Manager::Chocolatey);
    std::fs::write(temp.path().join("winget.exe"), b"fixture")?;
    std::fs::write(temp.path().join("mise.exe"), b"fixture")?;
    std::fs::write(temp.path().join("scoop.cmd"), b"fixture")?;
    let managers = platform_plans(&dirs)
        .into_iter()
        .map(|plan| plan.manager)
        .collect::<Vec<_>>();
    assert_eq!(
        managers,
        [
            Manager::Winget,
            Manager::Mise,
            Manager::Chocolatey,
            Manager::Scoop
        ]
    );
    Ok(())
}

#[test]
fn missing_windows_executables_do_not_create_plans() {
    let temp = TempDir::new().unwrap();
    for manager in [Manager::Winget, Manager::Scoop] {
        assert!(discover(manager, &[temp.path().to_owned()]).is_none());
    }
}

/// `sudo -- <path>` skips sudo's `secure_path`, so a file the user could have
/// put on their own `PATH` must never be the one run as root.
#[cfg(unix)]
#[test]
fn a_users_own_apt_get_is_never_run_through_sudo() {
    use std::os::unix::fs::PermissionsExt;

    if crate::platform::is_root() {
        return; // root runs apt-get directly, and owns what it creates here
    }
    let temp = TempDir::new().expect("tempdir");
    for name in ["apt-get", "brew"] {
        let file = temp.path().join(name);
        std::fs::write(&file, b"fixture").expect("file");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
    }
    let directories = [temp.path().to_owned()];

    let apt = discover(Manager::Apt, &directories).map(|plan| plan.executable);
    assert!(apt.is_none(), "sudo would run {apt:?}");
    let brew = discover(Manager::Brew, &directories).expect("brew runs as the user");
    assert_eq!(brew.elevation, Elevation::CurrentUser);
}

#[cfg(unix)]
#[test]
fn sudo_runs_only_what_root_alone_can_write() {
    use super::super::discovery::only_root_writes;

    assert!(only_root_writes(0, 0o100_755, 0, 0o40_755));
    for (uid, mode, dir_uid, dir_mode) in [
        (501, 0o100_755, 0, 0o40_755),
        (0, 0o100_775, 0, 0o40_755),
        (0, 0o100_757, 0, 0o40_755),
        (0, 0o100_755, 501, 0o40_755),
        (0, 0o100_755, 0, 0o40_775),
        (0, 0o100_755, 0, 0o41_777),
    ] {
        assert!(
            !only_root_writes(uid, mode, dir_uid, dir_mode),
            "{uid} {mode:o} {dir_uid} {dir_mode:o}"
        );
    }
}

#[cfg(unix)]
#[test]
fn sudo_policy_checks_file_and_parent_permissions_even_for_root_runs() {
    use std::os::unix::fs::PermissionsExt;

    let temp = TempDir::new().expect("tempdir");
    let file = temp.path().join("apt-get");
    std::fs::write(&file, b"fixture").expect("file");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o777)).expect("writable");
    assert!(!discovery::may_run_as(&file, Elevation::Sudo));
    assert!(!discovery::may_run_as(
        &temp.path().join("missing"),
        Elevation::Sudo
    ));
}
