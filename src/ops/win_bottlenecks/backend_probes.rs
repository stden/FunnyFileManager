//! Purpose: Individual live Windows probes for CPU, RAM, disk, startup, NTFS, and `SysMain`.

use std::io;
use std::path::PathBuf;
use std::process::Output;

use super::parse::{
    classify_cpu, classify_disk_and_temp, classify_memory, classify_power_plan_with_throttle,
};
use super::parse_helpers::{
    classify_ntfs_last_access, classify_startup, classify_sysmain, count_reg_values,
    parse_ac_power_index, parse_reg_dword,
};
use super::temp_clean::measure_dir_bytes;
use super::types::{
    BackgroundApps, Diagnosis, DiskCapacity, GameMode, MemoryUsage, PowerScheme, StartupDelay,
};
use crate::models::tasks::ProcessSample;
use crate::models::win_bottlenecks::{BottleneckFinding, BottleneckId};
use crate::ops::windows_tools::decode_output;
use crate::values::entry::FileSize;

/// Collects live Windows host metrics across all 7 bottleneck checks.
pub(super) fn probe_all(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Vec<BottleneckFinding> {
    // Overlap the sampling interval with local reads, before launching system tools.
    let ((procs, sample, disk), load) = crate::platform::sample_cpu_during(|| {
        let mut owners = crate::platform::WinOwnerCache::default();
        let procs = crate::platform::list_processes(&mut owners).map_or_default(|(list, _)| list);
        (
            procs,
            crate::platform::read_system_sample().ok(),
            probe_disk(),
        )
    });
    vec![
        probe_power(run).into_finding(BottleneckId::PowerThrottling),
        disk.into_finding(BottleneckId::LowDiskAndTemp),
        probe_mem(sample.as_ref(), &procs, run).into_finding(BottleneckId::MemoryPressure),
        probe_cpu(load.ok(), &procs, run).into_finding(BottleneckId::CpuContention),
        probe_startup(run).into_finding(BottleneckId::StartupBloat),
        probe_ntfs(run).into_finding(BottleneckId::NtfsLastAccess),
        probe_sysmain(run).into_finding(BottleneckId::SysMainDiskIo),
    ]
}

fn probe_power(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> Diagnosis {
    let text = run_stdout("powercfg.exe", &["/getactivescheme"], run).unwrap_or_default();
    let is_balanced = matches!(PowerScheme::parse(&text), Some(PowerScheme::Balanced));
    let ac_throttle = if is_balanced {
        run_stdout(
            "powercfg.exe",
            &[
                "/query",
                "SCHEME_CURRENT",
                "SUB_PROCESSOR",
                "PROCTHROTTLEMAX",
            ],
            run,
        )
        .and_then(|out| parse_ac_power_index(&out))
    } else {
        None
    };
    classify_power_plan_with_throttle(&text, ac_throttle)
}

fn probe_disk() -> Diagnosis {
    let temp = std::env::temp_dir();
    let temp_size = measure_dir_bytes(&temp, 4_000);
    let root = temp
        .ancestors()
        .last()
        .map_or_else(|| PathBuf::from(r"C:\"), PathBuf::from);
    let capacity = crate::diskfree::capacity(&root).map(|c| DiskCapacity {
        free: FileSize::from_bytes(c.available),
        total: FileSize::from_bytes(c.total),
    });
    classify_disk_and_temp(capacity, temp_size)
}

fn probe_mem(
    sample: Option<&crate::models::tasks::SystemSample>,
    procs: &[ProcessSample],
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Diagnosis {
    let memory = sample.and_then(|s| s.memory).map(|m| MemoryUsage {
        used: FileSize::from_bytes(m.total.bytes().saturating_sub(m.available.bytes())),
        total: FileSize::from_bytes(m.total.bytes()),
    });
    let disabled = reg_dword(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        "GlobalUserDisabled",
        run,
    ) == Some(1);
    let bg_apps = if disabled {
        BackgroundApps::Disabled
    } else {
        BackgroundApps::Enabled
    };
    let top = procs
        .iter()
        .max_by_key(|p| p.memory.map_or(0, |m| m.resident.bytes()))
        .map(|p| p.name.as_str());
    classify_memory(memory, bg_apps, top)
}

pub(super) fn probe_cpu(
    cpu_pct: Option<f64>,
    procs: &[ProcessSample],
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Diagnosis {
    let game_mode = if reg_dword(
        r"HKCU\Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
        run,
    ) == Some(0)
    {
        GameMode::Off
    } else {
        GameMode::On
    };
    let top = procs
        .iter()
        .filter(|p| !p.name.eq_ignore_ascii_case("System Idle Process"))
        .max_by_key(|p| p.cpu_time)
        .map(|p| p.name.as_str());
    classify_cpu(cpu_pct, game_mode, top)
}

fn probe_startup(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> Diagnosis {
    let hkcu = run_stdout(
        "reg.exe",
        &[
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        ],
        run,
    )
    .map_or(0, |s| count_reg_values(&s));
    let hklm = run_stdout(
        "reg.exe",
        &[
            "query",
            r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run",
        ],
        run,
    )
    .map_or(0, |s| count_reg_values(&s));
    let delay = if reg_dword(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
        "StartupDelayInMSec",
        run,
    ) == Some(0)
    {
        StartupDelay::Disabled
    } else {
        StartupDelay::Default
    };
    classify_startup(hkcu.saturating_add(hklm), delay)
}

fn probe_ntfs(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> Diagnosis {
    let text = run_stdout(
        "fsutil.exe",
        &["behavior", "query", "disablelastaccess"],
        run,
    )
    .unwrap_or_default();
    classify_ntfs_last_access(&text)
}

fn probe_sysmain(run: &impl Fn(&str, &[&str]) -> io::Result<Output>) -> Diagnosis {
    let text = run_stdout("sc.exe", &["query", "SysMain"], run).unwrap_or_default();
    classify_sysmain(&text)
}

fn reg_dword(
    key: &str,
    value: &str,
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Option<u32> {
    let text = run_stdout("reg.exe", &["query", key, "/v", value], run)?;
    parse_reg_dword(&text, value)
}

fn run_stdout(
    program: &str,
    args: &[&str],
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Option<String> {
    let output = run(program, args).ok()?;
    output
        .status
        .success()
        .then(|| decode_output(&output.stdout))
}
