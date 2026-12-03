//! One confirmed operation over the package managers discovered on PATH.
use super::{
    Manager, StepExit, StepOutcome, UpdatePlan, CHOCO_NOTHING_TO_DO, CHOCO_REBOOT_INITIATED,
    CHOCO_REBOOT_REQUIRED,
};
use std::io;

#[derive(Debug, Clone)]
pub enum PackageJob {
    Upgrade(Vec<UpdatePlan>),
    ClearCaches(Vec<UpdatePlan>),
}

impl From<UpdatePlan> for PackageJob {
    fn from(plan: UpdatePlan) -> Self {
        Self::Upgrade(vec![plan])
    }
}

impl PackageJob {
    fn plans(&self) -> &[UpdatePlan] {
        match self {
            Self::Upgrade(plans) | Self::ClearCaches(plans) => plans,
        }
    }

    pub(crate) fn timing_label(&self) -> String {
        let operation = match self {
            Self::Upgrade(_) => "PackageUpdate",
            Self::ClearCaches(_) => "PackageCacheClear",
        };
        let managers = self
            .plans()
            .iter()
            .map(|plan| plan.manager.label())
            .collect::<Vec<_>>()
            .join("+");
        format!("{operation}/{managers}")
    }

    fn commands(&self, manager: Manager) -> &'static [&'static [&'static str]] {
        match self {
            Self::Upgrade(_) => manager.commands(),
            Self::ClearCaches(_) => match manager {
                Manager::Mise => &[&["cache", "clear"]],
                Manager::Chocolatey => &[&["cache", "remove", "-y"]],
                Manager::Apt | Manager::Brew => &[],
            },
        }
    }

    fn steps(&self) -> impl Iterator<Item = (&UpdatePlan, &'static [&'static str])> {
        self.plans().iter().flat_map(|plan| {
            self.commands(plan.manager)
                .iter()
                .map(move |&args| (plan, args))
        })
    }

    pub(crate) fn description(&self) -> String {
        self.steps()
            .map(|(plan, args)| plan.command_line(args))
            .collect::<Vec<_>>()
            .join(" && ")
    }

    pub(crate) fn run(
        &self,
        mut run: impl FnMut(&UpdatePlan, &[&str]) -> io::Result<StepOutcome>,
    ) -> io::Result<String> {
        for (plan, args) in self.steps() {
            let outcome = run(plan, args)?;
            match (self, plan.manager, outcome.exit) {
                (_, _, StepExit::Code(0))
                | (Self::Upgrade(_), Manager::Chocolatey, StepExit::Code(CHOCO_NOTHING_TO_DO)) => {}
                (
                    Self::Upgrade(_),
                    Manager::Chocolatey,
                    StepExit::Code(CHOCO_REBOOT_INITIATED | CHOCO_REBOOT_REQUIRED),
                ) => return Ok("Packages updated; restart required".to_owned()),
                _ => return Err(io::Error::other(plan.failure(args, &outcome))),
            }
        }
        Ok(match self {
            Self::Upgrade(_) => "Package update completed",
            Self::ClearCaches(_) => "Package caches cleared",
        }
        .to_owned())
    }
}
