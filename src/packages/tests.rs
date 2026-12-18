//! Purpose: unit tests for package update plans, one topic per child module.

use super::*;
use std::{io, path::Path};

mod tests_discovery;
mod tests_execute;
mod tests_plan;

fn exited(code: i32, reason: Option<&str>) -> StepOutcome {
    StepOutcome {
        exit: StepExit::Code(code),
        reason: reason.map(str::to_owned),
    }
}

fn apt(elevation: Elevation) -> UpdatePlan {
    UpdatePlan {
        manager: Manager::Apt,
        executable: PathBuf::from("/usr/bin/apt-get"),
        elevation,
    }
}

impl UpdatePlan {
    fn execute_with(
        &self,
        mut run: impl FnMut(&Path, &[&str]) -> io::Result<StepOutcome>,
    ) -> io::Result<String> {
        PackageJob::Upgrade(vec![self.clone()]).run(|step| match step {
            PackageStep::Manager { plan, args } => run(&plan.executable, args),
            PackageStep::WindowsUpdate => Err(io::Error::other("unexpected Windows Update step")),
        })
    }
}
