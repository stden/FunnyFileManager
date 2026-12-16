//! Purpose: Live Windows system execution and bottleneck remediations.

use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use super::parse::HIGH_PERF_GUID;
use super::{backend_probes, temp_clean};
use crate::models::win_bottlenecks::{BottleneckFinding, BottleneckId};

const SERVICE_NOT_ACTIVE: i32 = 1062;

/// Probes every Windows performance bottleneck on the current host.
pub(super) fn probe_all(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Vec<BottleneckFinding> {
    backend_probes::probe_all(run)
}

/// Applies the remediation for a single Windows performance bottleneck.
pub(super) fn fix_one(
    id: BottleneckId,
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    match id {
        BottleneckId::PowerThrottling => fix_power(run),
        BottleneckId::LowDiskAndTemp => {
            temp_clean::clean_temp_dir(&std::env::temp_dir()).map(|_| ())
        }
        BottleneckId::MemoryPressure => fix_memory(run),
        BottleneckId::CpuContention => fix_cpu(run),
        BottleneckId::StartupBloat => fix_startup(run),
        BottleneckId::NtfsLastAccess => ensure_ok(
            "fsutil.exe",
            &["behavior", "set", "disablelastaccess", "1"],
            run,
        ),
        BottleneckId::SysMainDiskIo => fix_sysmain(run),
    }
}

fn fix_power(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> io::Result<()> {
    if ensure_ok("powercfg.exe", &["/setactive", HIGH_PERF_GUID], run).is_ok() {
        return Ok(());
    }
    ensure_ok(
        "powercfg.exe",
        &[
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "SUB_PROCESSOR",
            "PROCTHROTTLEMAX",
            "100",
        ],
        run,
    )?;
    ensure_ok("powercfg.exe", &["/setactive", "SCHEME_CURRENT"], run)
}

fn fix_memory(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> io::Result<()> {
    reg_dword_set(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        "GlobalUserDisabled",
        "1",
        run,
    )?;
    reg_dword_set(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search",
        "BackgroundAppGlobalToggle",
        "0",
        run,
    )
}

fn fix_cpu(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> io::Result<()> {
    reg_dword_set(
        r"HKCU\Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
        "1",
        run,
    )
}

fn fix_startup(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> io::Result<()> {
    reg_dword_set(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
        "StartupDelayInMSec",
        "0",
        run,
    )?;
    reg_dword_set(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
        "WaitForIdleState",
        "0",
        run,
    )
}

fn fix_sysmain(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> io::Result<()> {
    ensure_ok("sc.exe", &["config", "SysMain", "start=", "demand"], run)?;
    let output = run("sc.exe", &["stop", "SysMain"])?;
    if output.status.success() || output.status.code() == Some(SERVICE_NOT_ACTIVE) {
        return Ok(());
    }
    Err(io::Error::other(command_error("sc.exe", &output)))
}

fn reg_dword_set(
    key: &str,
    value: &str,
    data: &str,
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    ensure_ok(
        "reg.exe",
        &["add", key, "/v", value, "/t", "REG_DWORD", "/d", data, "/f"],
        run,
    )
}

fn ensure_ok(
    program: &str,
    args: &[&str],
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> io::Result<()> {
    let output = run(program, args)?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(command_error(program, &output)))
}

/// Runs a Windows system tool resolved cleanly from `%SystemRoot%\System32`.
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
