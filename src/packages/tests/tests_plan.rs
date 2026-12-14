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

#[test]
fn windows_plans_offer_independent_update_and_cache_jobs_for_every_manager_found() {
    use crate::packages::PackageJob;
    let plans: Vec<_> = [Manager::Mise, Manager::Chocolatey]
        .into_iter()
        .map(|manager| UpdatePlan {
            manager,
            ..apt(Elevation::CurrentUser)
        })
        .collect();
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
    let message = clean
        .run(|plan, args| {
            calls.push(plan.command_line(args));
            Ok(exited(0, None))
        })
        .expect("clean");
    assert_eq!(calls, ["mise cache clear", "choco cache remove -y"]);
    assert_eq!(message, "Package caches cleared");
    assert!(clean.run(|_, _| Ok(exited(2, None))).is_err());
}

#[test]
fn package_job_timing_label_names_operation_and_managers() {
    use crate::packages::PackageJob;
    let update = PackageJob::Upgrade(vec![apt(Elevation::CurrentUser)]);
    let clean = PackageJob::ClearCaches(vec![apt(Elevation::CurrentUser)]);
    assert_eq!(update.timing_label(), "PackageUpdate/apt-get");
    assert_eq!(clean.timing_label(), "PackageCacheClear/apt-get");
}
