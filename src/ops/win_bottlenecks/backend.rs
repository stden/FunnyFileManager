//! Purpose: Live Windows system execution and bottleneck remediations.

use std::io;
use std::process::Output;

use super::parse::HIGH_PERF_GUID;
use super::{backend_probes, temp_clean};
use crate::models::win_bottlenecks::{BottleneckFinding, BottleneckId};
use crate::ops::windows_tools::{command_error, ensure_success};

pub(super) use crate::ops::windows_tools::run_system;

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
        BottleneckId::NtfsLastAccess => ensure_success(
            "fsutil.exe",
            &["behavior", "set", "disablelastaccess", "1"],
            run,
        ),
        BottleneckId::SysMainDiskIo => fix_sysmain(run),
    }
}

fn fix_power(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> io::Result<()> {
    if ensure_success("powercfg.exe", &["/setactive", HIGH_PERF_GUID], run).is_ok() {
        return Ok(());
    }
    ensure_success(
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
    ensure_success("powercfg.exe", &["/setactive", "SCHEME_CURRENT"], run)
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
    ensure_success("sc.exe", &["config", "SysMain", "start=", "demand"], run)?;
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
    ensure_success(
        "reg.exe",
        &["add", key, "/v", value, "/t", "REG_DWORD", "/d", data, "/f"],
        run,
    )
}

#[cfg(test)]
mod tests;
