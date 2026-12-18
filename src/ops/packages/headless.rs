//! Purpose: Package updates in a private PTY, never a UAC or console window.
#![allow(
    clippy::unnecessary_wraps,
    reason = "headless package update module — return type kept for consistency with surrounding code"
)]

use crate::{
    models::App,
    packages::{PackageStep, StepExit, StepOutcome, UpdatePlan},
    terminal::headless,
};
use std::{io, path::Path, process::Command};

pub(super) fn run(app: &mut App) -> io::Result<()> {
    let Some(job) = app.package_update.take() else {
        return Ok(());
    };
    let cwd = app.get_active_panel_ref().path.clone();
    let result = job.run(|step| {
        let (mut cmd, label) = headless_step(step)?;
        app.console.record_command(&cwd, &label);
        let outcome = headless::run(cmd.current_dir(&cwd))?;
        let output = String::from_utf8_lossy(&outcome.output);
        app.console.record_output(&output);
        Ok(StepOutcome {
            exit: StepExit::Code(i32::from_ne_bytes(outcome.code.to_ne_bytes())),
            reason: crate::console::first_drawable(output.lines().rev()),
        })
    });
    let status = super::outcome_status(&job, result, headless::cancelled() == Some(true));
    app.record_run_outcome(status);
    Ok(())
}

fn headless_step(step: PackageStep<'_>) -> io::Result<(Command, String)> {
    match step {
        PackageStep::Manager { plan, args } => Ok((
            command(plan, &plan.executable, args),
            plan.command_line(args),
        )),
        PackageStep::WindowsUpdate => super::command::step_command(step),
    }
}

#[cfg(unix)]
fn command(plan: &UpdatePlan, path: &Path, args: &[&str]) -> Command {
    super::command::command(plan, path, args)
}

#[cfg(windows)]
fn command(_: &UpdatePlan, path: &Path, args: &[&str]) -> Command {
    // Automation uses its own account's privileges; it must not open a UAC UI.
    let mut command = Command::new(path);
    command.args(args);
    command
}

#[cfg(test)]
mod tests;
