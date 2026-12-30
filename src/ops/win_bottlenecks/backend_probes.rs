//! Purpose: Individual live Windows probes for CPU, RAM, disk, startup, NTFS, and `SysMain`.

use std::io;
use std::path::PathBuf;
use std::process::Output;

use super::parse::{
    classify_cpu, classify_disk_and_temp, classify_memory, classify_power_plan, classify_startup,
};
use super::parse_helpers::{
    classify_ntfs_last_access, classify_sysmain, count_reg_values, parse_reg_dword,
};
use super::temp_clean::measure_dir_bytes;
use crate::models::tasks::ProcessSample;
use crate::models::win_bottlenecks::{BottleneckFinding, BottleneckId};

/// Collects live Windows host metrics across all 7 bottleneck checks.
pub(super) fn probe_all(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> Vec<BottleneckFinding> {
    let mut owners = crate::platform::WinOwnerCache::default();
    let procs = crate::platform::list_processes(&mut owners).map_or_default(|(list, _)| list);
    let sample = crate::platform::read_system_sample().ok();
    vec![
        finding(BottleneckId::PowerThrottling, probe_power(run)),
        finding(BottleneckId::LowDiskAndTemp, probe_disk()),
        finding(
            BottleneckId::MemoryPressure,
            probe_mem(sample.as_ref(), &procs, run),
        ),
        finding(BottleneckId::CpuContention, probe_cpu(&procs, run)),
        finding(BottleneckId::StartupBloat, probe_startup(run)),
        finding(BottleneckId::NtfsLastAccess, probe_ntfs(run)),
        finding(BottleneckId::SysMainDiskIo, probe_sysmain(run)),
    ]
}

fn finding(
    id: BottleneckId,
    (severity, detail): (crate::models::win_bottlenecks::BottleneckSeverity, String),
) -> BottleneckFinding {
    BottleneckFinding {
        id,
        severity,
        detail,
        checked: false,
    }
}

fn probe_power(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
    let text = run_stdout("powercfg.exe", &["/getactivescheme"], run).unwrap_or_default();
    classify_power_plan(&text)
}

fn probe_disk() -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
    let temp = std::env::temp_dir();
    let temp_bytes = measure_dir_bytes(&temp, 4_000);
    let root = temp
        .ancestors()
        .last()
        .map_or_else(|| PathBuf::from(r"C:\"), PathBuf::from);
    let (free, total) = crate::diskfree::capacity(&root).map_or((0, 0), |c| (c.available, c.total));
    classify_disk_and_temp(free, total, temp_bytes)
}

fn probe_mem(
    sample: Option<&crate::models::tasks::SystemSample>,
    procs: &[ProcessSample],
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
    let (total, avail) = sample
        .and_then(|s| s.memory)
        .map_or((0, 0), |m| (m.total.bytes(), m.available.bytes()));
    let used = total.saturating_sub(avail);
    let disabled = reg_dword(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        "GlobalUserDisabled",
        run,
    ) == Some(1);
    let top = procs
        .iter()
        .max_by_key(|p| p.memory.map_or(0, |m| m.resident.bytes()))
        .map(|p| p.name.as_str());
    classify_memory(used, total, disabled, top)
}

fn probe_cpu(
    procs: &[ProcessSample],
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
    let cpu = crate::platform::cpu_load_percent().unwrap_or(0.0);
    let game_mode = reg_dword(
        r"HKCU\Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
        run,
    ) == Some(1);
    let top = procs
        .iter()
        .filter(|p| !p.name.eq_ignore_ascii_case("System Idle Process"))
        .max_by_key(|p| p.cpu_time)
        .map(|p| p.name.as_str());
    classify_cpu(cpu, game_mode, top)
}

fn probe_startup(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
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
    let delay_disabled = reg_dword(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
        "StartupDelayInMSec",
        run,
    ) == Some(0);
    classify_startup(hkcu.saturating_add(hklm), delay_disabled)
}

fn probe_ntfs(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
    let text = run_stdout(
        "fsutil.exe",
        &["behavior", "query", "disablelastaccess"],
        run,
    )
    .unwrap_or_default();
    classify_ntfs_last_access(&text)
}

fn probe_sysmain(
    run: &impl Fn(&str, &[&str]) -> io::Result<Output>,
) -> (crate::models::win_bottlenecks::BottleneckSeverity, String) {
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
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}
