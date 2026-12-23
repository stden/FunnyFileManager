//! Purpose: What a plan runs — its description and the unattended flags.

use super::*;

/// The dialog is the last chance to see what will run; a plan that goes
/// through sudo says so.
#[test]
fn a_plan_that_needs_sudo_shows_it_in_its_description() {
    assert_eq!(
        apt(Elevation::Sudo).description(),
        "sudo apt-get update && sudo apt-get upgrade -y"
    );
    assert_eq!(
        apt(Elevation::CurrentUser).description(),
        "apt-get update && apt-get upgrade -y"
    );
}

/// The menu suspends the TUI and gives the terminal to the package manager, so
/// a command that stops to ask "Do you want to continue? [Y/n]" hangs with no
/// way to answer. Every manager that has a confirmation flag must pass it.
#[test]
fn every_upgrade_runs_unattended() {
    for manager in [Manager::Chocolatey, Manager::Apt, Manager::Brew] {
        let upgrade = manager
            .commands()
            .iter()
            .find(|args| args.contains(&"upgrade"))
            .expect("every manager upgrades something");

        // `brew` has no confirmation flag and never prompts; the other two do.
        let wants_flag = manager != Manager::Brew;
        assert_eq!(
            upgrade.contains(&"-y"),
            wants_flag,
            "{} upgrade args: {upgrade:?}",
            manager.label()
        );
    }
}

fn plan_for(manager: Manager) -> UpdatePlan {
    UpdatePlan {
        manager,
        ..apt(Elevation::CurrentUser)
    }
}

fn run_mgr(step: PackageStep<'_>, calls: &mut Vec<String>) -> io::Result<StepOutcome> {
    let PackageStep::Manager { plan, args } = step else {
        return Err(io::Error::other("unexpected step"));
    };
    calls.push(plan.command_line(args));
    Ok(exited(0, None))
}

#[test]
fn windows_plans_offer_independent_update_and_cache_jobs_for_every_manager_found() {
    let plans = vec![plan_for(Manager::Mise), plan_for(Manager::Chocolatey)];
    let update = PackageJob::Upgrade(plans.clone());
    let clean = PackageJob::ClearCaches(plans);
    assert_eq!(
        update.description(),
        "mise upgrade --inactive --yes && choco upgrade all -y"
    );
    assert_eq!(
        clean.description(),
        "mise cache clear && choco cache remove -y"
    );
    let mut calls = Vec::new();
    let message = clean.run(|step| run_mgr(step, &mut calls)).expect("clean");
    assert_eq!(calls, ["mise cache clear", "choco cache remove -y"]);
    assert_eq!(message, "Package caches cleared");
    assert!(clean.run(|_| Ok(exited(2, None))).is_err());
}

#[test]
fn package_job_timing_label_names_operation_and_managers() {
    let update = PackageJob::Upgrade(vec![apt(Elevation::CurrentUser)]);
    let clean = PackageJob::ClearCaches(vec![apt(Elevation::CurrentUser)]);
    assert_eq!(update.timing_label(), "PackageUpdate/apt-get");
    assert_eq!(clean.timing_label(), "PackageCacheClear/apt-get");
    assert_eq!(PackageJob::WindowsUpdate.timing_label(), "WindowsUpdate");
}

#[test]
fn winget_scoop_and_windows_update_handle_empty_and_reboot_codes() {
    let (winget, scoop) = (plan_for(Manager::Winget), plan_for(Manager::Scoop));
    assert!(!PackageJob::ClearCaches(vec![winget.clone()]).has_steps());
    let combo = PackageJob::UpgradeWithWindowsUpdate(vec![winget, scoop]);
    assert!(combo.has_steps());
    assert_eq!(combo.timing_label(), "WindowsAndPackageUpdate/winget+scoop");
    let mut ran = Vec::new();
    let out = combo
        .run(|step| match step {
            PackageStep::WindowsUpdate => {
                ran.push("wu".to_owned());
                Ok(exited(3010, None))
            }
            PackageStep::Manager { plan, args } => {
                ran.push(plan.command_line(args));
                let empty = -1_978_335_189;
                Ok(exited(
                    if plan.manager == Manager::Winget {
                        empty
                    } else {
                        0
                    },
                    None,
                ))
            }
        })
        .expect("resilient multi-manager run");
    assert_eq!(ran.len(), 4);
    assert!(out.contains("restart required"), "{out}");
}

#[test]
fn windows_update_job_reports_success_reboot_and_failure() {
    let job = PackageJob::WindowsUpdate;
    assert_eq!(
        job.description(),
        "Windows Update (scan, download, install)"
    );
    assert_eq!(
        job.run(|_| Ok(exited(0, None))).expect("ok"),
        "Windows Update completed"
    );
    assert!(job
        .run(|_| Ok(exited(3010, None)))
        .expect("reboot")
        .contains("restart"));
    let err = job
        .run(|_| Ok(exited(5, Some("Access denied"))))
        .expect_err("denied");
    assert!(err
        .to_string()
        .contains("Windows Update exited with code 5"));
}
