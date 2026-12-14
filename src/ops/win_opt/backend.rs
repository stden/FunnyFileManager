//! Purpose: Live Windows probing and application via `powercfg.exe` and `reg.exe`.

use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use super::parse::{
    evaluate_reg_status, parse_active_power_scheme, reg_spec, RegSpec, BALANCED_GUID,
    HIGH_PERFORMANCE_GUID,
};
use crate::models::win_opt::{OptimizationId, OptimizationStatus};

/// Probes the current state of one optimization on Windows.
pub(super) fn probe(
    id: OptimizationId,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> OptimizationStatus {
    match reg_spec(id) {
        Some(spec) => probe_registry(id, spec, run),
        None => probe_power_plan(run),
    }
}

/// Applies the optimized value for one item.
pub(super) fn apply(
    id: OptimizationId,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    match reg_spec(id) {
        Some(spec) => reg_set(spec, spec.optimized, run),
        None => set_power_scheme(HIGH_PERFORMANCE_GUID, run),
    }
}

/// Reverts one item to its Windows default value.
pub(super) fn revert(
    id: OptimizationId,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    match reg_spec(id) {
        Some(spec) => reg_set(spec, spec.default, run),
        None => set_power_scheme(BALANCED_GUID, run),
    }
}

fn probe_power_plan(run: impl FnOnce(&str, &[&str]) -> io::Result<Output>) -> OptimizationStatus {
    let Ok(output) = run("powercfg.exe", &["/getactivescheme"]) else {
        return OptimizationStatus::Unknown;
    };
    if !output.status.success() {
        return OptimizationStatus::Unknown;
    }
    parse_active_power_scheme(&String::from_utf8_lossy(&output.stdout))
}

fn probe_registry(
    id: OptimizationId,
    spec: RegSpec,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> OptimizationStatus {
    let Ok(output) = run("reg.exe", &["query", spec.key, "/v", spec.value]) else {
        return OptimizationStatus::Unknown;
    };
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        evaluate_reg_status(id, Some(&stdout))
    } else {
        evaluate_reg_status(id, None)
    }
}

fn set_power_scheme(
    guid: &str,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    ensure_success("powercfg.exe", &["/setactive", guid], run)
}

fn reg_set(
    spec: RegSpec,
    data: &str,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    ensure_success(
        "reg.exe",
        &[
            "add", spec.key, "/v", spec.value, "/t", spec.kind, "/d", data, "/f",
        ],
        run,
    )
}

fn ensure_success(
    program: &str,
    args: &[&str],
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    let output = run(program, args)?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(command_error(program, &output)))
}

pub(super) fn run_system(program: &str, args: &[&str]) -> io::Result<Output> {
    let executable = crate::platform::system_directory()?.join(program);
    run_program(&executable, args)
}

fn run_program(program: &Path, args: &[&str]) -> io::Result<Output> {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
}

fn command_error(program: &str, output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if !stderr.is_empty() {
        return stderr;
    }
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !stdout.is_empty() {
        return stdout;
    }
    format!("{program} exited with status {}", output.status)
}

#[cfg(test)]
mod tests;
