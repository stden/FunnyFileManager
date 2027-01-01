//! Purpose: Direct unit tests for `run_step`, `execute`, and `outcome_status`.

#[cfg(windows)]
use super::execute;
use super::{outcome_status, run_step};
use crate::status::Status;
#[cfg(windows)]
use crate::{
    models::{App, Panel},
    packages::{Elevation, Manager, UpdatePlan},
};
use std::{io, process::Command};

#[test]
fn run_step_captures_stderr_and_reports_spawn_failure() {
    #[cfg(windows)]
    let cmd = {
        let mut c = Command::new("cmd.exe");
        c.args(["/D", "/C", "echo step-err 1>&2 & exit /b 9"]);
        c
    };
    #[cfg(not(windows))]
    let cmd = {
        let mut c = Command::new("sh");
        c.args(["-c", "echo step-err >&2; exit 9"]);
        c
    };
    let (status, stderr) = run_step(cmd).expect("spawned");
    assert_eq!(status.code(), Some(9));
    assert!(stderr.contains("step-err"), "{stderr}");

    let missing = Command::new("definitely-missing-ffm-binary-xyz");
    let err = run_step(missing).expect_err("missing binary");
    assert!(err.to_string().contains("cannot start"));
}

#[test]
fn package_cancellation_identifies_the_selected_operation() {
    assert_eq!(
        outcome_status(
            &crate::packages::PackageJob::Upgrade(vec![]),
            Err(io::Error::other("aborted")),
            true
        ),
        Status::PackageUpdateCancelled
    );
    assert_eq!(
        outcome_status(
            &crate::packages::PackageJob::ClearCaches(vec![]),
            Err(io::Error::other("aborted")),
            true
        ),
        Status::CommandOutput("Package cache cleanup cancelled".into())
    );
}

#[test]
fn windows_update_cancellation_reports_status() {
    assert_eq!(
        outcome_status(
            &crate::packages::PackageJob::WindowsUpdate,
            Err(io::Error::other("aborted")),
            true
        ),
        Status::CommandOutput("Windows Update cancelled".to_owned())
    );
}

#[cfg(windows)]
#[test]
fn execute_runs_current_user_fixture_script_on_windows() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let script = temp.path().join("fake-mgr.cmd");
    std::fs::write(&script, "@echo off\r\nexit /b 0\r\n").expect("write cmd");
    let mut app = App::with_panels(
        Panel::new(temp.path().to_owned()).expect("left"),
        Panel::new(temp.path().to_owned()).expect("right"),
    );
    let plan = UpdatePlan {
        manager: Manager::Brew,
        executable: script,
        elevation: Elevation::CurrentUser,
    };
    let summary = execute(&plan.into(), &mut app).expect("execute cmd");
    assert!(summary.contains("completed"), "{summary}");
}

#[cfg(windows)]
#[test]
fn cache_menu_choice_runs_both_fixture_managers_in_order() -> io::Result<()> {
    let (root, mut app, plans) = cache_fixture()?;
    super::open_with(&mut app, plans);
    let crate::models::Overlay::MenuDialog(dialog) = &app.overlay else {
        panic!("dialog")
    };
    let crate::models::MenuDialog::Choices { rows, selected, .. } = dialog.as_ref() else {
        panic!("choices")
    };
    assert_eq!(*selected, 0);
    let target = rows[2].target.clone();
    crate::ops::menu::choose(&mut app, target)?;
    let host = crate::terminal::headless::HeadlessHost::new();
    let _scope = host.enter();
    super::headless::run(&mut app)?;
    let calls = std::fs::read_to_string(root.path().join("calls.log"))?;
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["cache clear", "cache remove -y"]
    );
    assert_eq!(app.status_text(), "Package caches cleared");
    Ok(())
}

#[cfg(windows)]
fn cache_fixture() -> io::Result<(tempfile::TempDir, App, Vec<UpdatePlan>)> {
    let (root, app, mut mise) = super::tests::fixture();
    mise.manager = Manager::Mise;
    mise.executable = root.path().join("fake mise.cmd");
    let choco = UpdatePlan {
        manager: Manager::Chocolatey,
        executable: root.path().join("fake choco.cmd"),
        elevation: mise.elevation,
    };
    for plan in [&mise, &choco] {
        std::fs::write(
            &plan.executable,
            "@echo off\r\necho %*>>calls.log\r\nexit /b 0\r\n",
        )?;
    }
    Ok((root, app, vec![mise, choco]))
}

#[cfg(windows)]
#[test]
fn windows_menu_offers_upgrade_caches_windows_update_and_combined() -> io::Result<()> {
    let (_root, mut app, plans) = cache_fixture()?;
    super::open_with(&mut app, plans);
    let crate::models::Overlay::MenuDialog(dialog) = &app.overlay else {
        panic!("dialog")
    };
    let crate::models::MenuDialog::Choices { rows, .. } = dialog.as_ref() else {
        panic!("choices")
    };
    assert_eq!(rows.len(), 5);
    assert!(rows[3].label.contains("Windows Update"));
    assert!(rows[4]
        .label
        .contains("Windows Update (scan, download, install) &&"));
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_menu_offers_standalone_windows_update_without_package_managers() {
    let (_temp, mut app, _) = super::tests::fixture();
    super::open_with(&mut app, vec![]);
    let crate::models::Overlay::MenuDialog(dialog) = &app.overlay else {
        panic!("dialog")
    };
    let crate::models::MenuDialog::Choices { rows, .. } = dialog.as_ref() else {
        panic!("choices")
    };
    assert_eq!(rows.len(), 2);
    assert!(rows[1].label.contains("Windows Update"));
}

#[test]
fn apt_cache_cleanup_offers_no_command() {
    let (_temp, _app, plan) = super::tests::fixture();
    assert_eq!(
        crate::packages::PackageJob::ClearCaches(vec![plan]).description(),
        ""
    );
}
