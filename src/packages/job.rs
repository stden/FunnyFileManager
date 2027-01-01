//! One confirmed operation over the package managers and OS updates.
use super::{Manager, StepExit, StepOutcome, UpdatePlan};
use std::io;

pub const CHOCO_NOTHING_TO_DO: i32 = 2;
const REBOOT_INITIATED: i32 = 1641;
const REBOOT_REQUIRED: i32 = 3010;
const WINGET_NO_UPGRADE_FOUND: i32 = -1_978_335_189;
const WINGET_NO_APPLICABLE_INSTALLER: i32 = -1_978_335_216;
const WINGET_REBOOT_REQUIRED: i32 = -1_978_335_167;
const WINGET_REBOOT_TO_FINISH: i32 = -1_978_334_967;
const WINGET_REBOOT_INITIATED: i32 = -1_978_334_965;

#[derive(Debug, Clone, Copy)]
pub enum PackageStep<'a> {
    Manager {
        plan: &'a UpdatePlan,
        args: &'static [&'static str],
    },
    WindowsUpdate,
}

#[derive(Debug, Clone)]
pub enum PackageJob {
    Upgrade(Vec<UpdatePlan>),
    ClearCaches(Vec<UpdatePlan>),
    WindowsUpdate,
    UpgradeWithWindowsUpdate(Vec<UpdatePlan>),
}

impl From<UpdatePlan> for PackageJob {
    fn from(plan: UpdatePlan) -> Self {
        Self::Upgrade(vec![plan])
    }
}

impl PackageJob {
    fn plans(&self) -> &[UpdatePlan] {
        match self {
            Self::Upgrade(plans)
            | Self::ClearCaches(plans)
            | Self::UpgradeWithWindowsUpdate(plans) => plans,
            Self::WindowsUpdate => &[],
        }
    }

    #[cfg(any(windows, test))]
    pub(crate) fn has_steps(&self) -> bool {
        !self.steps().is_empty()
    }

    pub(crate) fn timing_label(&self) -> String {
        let operation = match self {
            Self::Upgrade(_) => "PackageUpdate",
            Self::ClearCaches(_) => "PackageCacheClear",
            Self::WindowsUpdate => return "WindowsUpdate".to_owned(),
            Self::UpgradeWithWindowsUpdate(_) => "WindowsAndPackageUpdate",
        };
        let managers = self
            .plans()
            .iter()
            .map(|plan| plan.manager.label())
            .collect::<Vec<_>>()
            .join("+");
        format!("{operation}/{managers}")
    }

    fn steps(&self) -> Vec<PackageStep<'_>> {
        let mut out = Vec::new();
        if matches!(
            self,
            Self::WindowsUpdate | Self::UpgradeWithWindowsUpdate(_)
        ) {
            out.push(PackageStep::WindowsUpdate);
        }
        let cache = matches!(self, Self::ClearCaches(_));
        for plan in self.plans() {
            let commands = if cache {
                cache_commands(plan.manager)
            } else {
                plan.manager.commands()
            };
            for &args in commands {
                out.push(PackageStep::Manager { plan, args });
            }
        }
        out
    }

    pub(crate) fn description(&self) -> String {
        self.steps()
            .into_iter()
            .map(|step| match step {
                PackageStep::WindowsUpdate => "Windows Update (scan, download, install)".to_owned(),
                PackageStep::Manager { plan, args } => plan.command_line(args),
            })
            .collect::<Vec<_>>()
            .join(" && ")
    }

    pub(crate) fn run(
        &self,
        mut run: impl FnMut(PackageStep<'_>) -> io::Result<StepOutcome>,
    ) -> io::Result<String> {
        let mut restart_required = false;
        for step in self.steps() {
            let outcome = run(step)?;
            handle_step_outcome(self, step, &outcome, &mut restart_required)?;
        }
        Ok(success_message(self, restart_required).to_owned())
    }
}

fn cache_commands(manager: Manager) -> &'static [&'static [&'static str]] {
    match manager {
        Manager::Mise => &[&["cache", "clear"]],
        Manager::Chocolatey => &[&["cache", "remove", "-y"]],
        Manager::Scoop => &[&["cache", "rm", "*"]],
        Manager::Winget | Manager::Apt | Manager::Brew => &[],
    }
}

fn handle_step_outcome(
    job: &PackageJob,
    step: PackageStep<'_>,
    outcome: &StepOutcome,
    restart_required: &mut bool,
) -> io::Result<()> {
    let upgrade = matches!(
        job,
        PackageJob::Upgrade(_) | PackageJob::UpgradeWithWindowsUpdate(_)
    );
    match (step, outcome.exit) {
        (_, StepExit::Code(0)) => Ok(()),
        (PackageStep::Manager { plan, .. }, StepExit::Code(CHOCO_NOTHING_TO_DO))
            if upgrade && plan.manager == Manager::Chocolatey =>
        {
            Ok(())
        }
        (
            PackageStep::Manager { plan, .. },
            StepExit::Code(WINGET_NO_UPGRADE_FOUND | WINGET_NO_APPLICABLE_INSTALLER),
        ) if upgrade && plan.manager == Manager::Winget => Ok(()),
        (PackageStep::WindowsUpdate, StepExit::Code(REBOOT_REQUIRED | REBOOT_INITIATED)) => {
            *restart_required = true;
            Ok(())
        }
        (PackageStep::Manager { plan, .. }, StepExit::Code(code))
            if is_manager_reboot(plan.manager, code) =>
        {
            *restart_required = true;
            Ok(())
        }
        _ => Err(io::Error::other(step_failure(step, outcome))),
    }
}

const fn is_manager_reboot(manager: Manager, code: i32) -> bool {
    matches!(manager, Manager::Chocolatey | Manager::Winget)
        && matches!(
            code,
            REBOOT_REQUIRED
                | REBOOT_INITIATED
                | WINGET_REBOOT_REQUIRED
                | WINGET_REBOOT_TO_FINISH
                | WINGET_REBOOT_INITIATED
        )
}

fn step_failure(step: PackageStep<'_>, outcome: &StepOutcome) -> String {
    match step {
        PackageStep::Manager { plan, args } => plan.failure(args, outcome),
        PackageStep::WindowsUpdate => {
            let headline = match outcome.exit {
                StepExit::Code(code) => format!("Windows Update exited with code {code}"),
                StepExit::Signal => "Windows Update was stopped by a signal".to_owned(),
            };
            match &outcome.reason {
                Some(reason) => format!("{headline}: {reason}"),
                None => headline,
            }
        }
    }
}

const fn success_message(job: &PackageJob, restart_required: bool) -> &'static str {
    match (job, restart_required) {
        (PackageJob::ClearCaches(_), _) => "Package caches cleared",
        (PackageJob::WindowsUpdate, true) => "Windows updates installed; restart required",
        (PackageJob::WindowsUpdate, false) => "Windows Update completed",
        (PackageJob::Upgrade(_) | PackageJob::UpgradeWithWindowsUpdate(_), true) => {
            "Packages updated; restart required"
        }
        (PackageJob::Upgrade(_), false) => "Package update completed",
        (PackageJob::UpgradeWithWindowsUpdate(_), false) => "Windows and package updates completed",
    }
}
