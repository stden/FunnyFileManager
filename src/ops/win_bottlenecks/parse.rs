//! Purpose: Pure parsers and classifiers for Windows performance bottlenecks.

use super::parse_helpers::{format_gib, tenths_percent};
use crate::models::win_bottlenecks::BottleneckSeverity;
use crate::ops::windows_tools::find_guid;

pub(super) const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub(super) const ULTIMATE_PERF_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
pub(super) const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub(super) const POWER_SAVER_GUID: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";

const GIB: u64 = 1024 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;

/// Evaluates `powercfg /getactivescheme` output.
#[must_use]
pub(super) fn classify_power_plan(output: &str) -> (BottleneckSeverity, String) {
    let Some(guid) = find_guid(output) else {
        return (
            BottleneckSeverity::Unknown,
            "Unable to read active power plan".to_owned(),
        );
    };
    if guid.eq_ignore_ascii_case(POWER_SAVER_GUID) {
        return (
            BottleneckSeverity::Critical,
            "Power Saver plan throttles CPU clock".to_owned(),
        );
    }
    if guid.eq_ignore_ascii_case(BALANCED_GUID) {
        return (
            BottleneckSeverity::Warning,
            "Balanced plan may throttle bursts".to_owned(),
        );
    }
    if guid.eq_ignore_ascii_case(HIGH_PERF_GUID) || guid.eq_ignore_ascii_case(ULTIMATE_PERF_GUID) {
        return (
            BottleneckSeverity::Healthy,
            "High/Ultimate Performance plan active".to_owned(),
        );
    }
    (
        BottleneckSeverity::Healthy,
        format!("Custom power scheme ({guid})"),
    )
}

/// Evaluates system drive free space and `%TEMP%` size.
#[must_use]
pub(super) fn classify_disk_and_temp(
    free_bytes: u64,
    total_bytes: u64,
    temp_bytes: u64,
) -> (BottleneckSeverity, String) {
    let free_pct = tenths_percent(free_bytes, total_bytes);
    let free_gb = format_gib(free_bytes);
    let temp_mb = temp_bytes / MIB;
    if free_pct < 100 || free_bytes < 15 * GIB {
        return (
            BottleneckSeverity::Critical,
            format!("{free_gb} GiB free ({temp_mb} MiB in %TEMP%)"),
        );
    }
    if free_pct < 200 || temp_bytes >= 256 * MIB {
        return (
            BottleneckSeverity::Warning,
            format!("{free_gb} GiB free; {temp_mb} MiB in %TEMP%"),
        );
    }
    (
        BottleneckSeverity::Healthy,
        format!("{free_gb} GiB free; {temp_mb} MiB in %TEMP%"),
    )
}

/// Evaluates RAM usage percentage and whether Windows background apps are disabled.
#[must_use]
pub(super) fn classify_memory(
    used_bytes: u64,
    total_bytes: u64,
    bg_disabled: bool,
    top_proc: Option<&str>,
) -> (BottleneckSeverity, String) {
    let used_pct = tenths_percent(used_bytes, total_bytes) / 10;
    let top_note = top_proc.map_or_else(String::new, |name| format!("; top: {name}"));
    if used_pct >= 85 {
        return (
            BottleneckSeverity::Critical,
            format!("{used_pct}% RAM used{top_note}"),
        );
    }
    if used_pct >= 75 || !bg_disabled {
        let bg = if bg_disabled {
            "bg apps off"
        } else {
            "background apps enabled"
        };
        return (
            BottleneckSeverity::Warning,
            format!("{used_pct}% RAM used; {bg}{top_note}"),
        );
    }
    (
        BottleneckSeverity::Healthy,
        format!("{used_pct}% RAM used; background apps limited{top_note}"),
    )
}

/// Evaluates live CPU utilization and Game Mode foreground scheduling status.
#[must_use]
pub(super) fn classify_cpu(
    cpu_pct: f64,
    game_mode_on: bool,
    top_proc: Option<&str>,
) -> (BottleneckSeverity, String) {
    let top_note = top_proc.map_or_else(String::new, |name| format!("; top: {name}"));
    if cpu_pct >= 80.0 {
        return (
            BottleneckSeverity::Critical,
            format!("CPU {cpu_pct:.0}% load{top_note}"),
        );
    }
    if cpu_pct >= 60.0 || !game_mode_on {
        let gm = if game_mode_on {
            "Game Mode on"
        } else {
            "Game Mode off"
        };
        return (
            BottleneckSeverity::Warning,
            format!("CPU {cpu_pct:.0}% load; {gm}{top_note}"),
        );
    }
    (
        BottleneckSeverity::Healthy,
        format!("CPU {cpu_pct:.0}% load; Game Mode on{top_note}"),
    )
}

/// Evaluates combined Run key startup entries and Explorer startup serialization delay.
#[must_use]
pub(super) fn classify_startup(
    run_entries: usize,
    delay_disabled: bool,
) -> (BottleneckSeverity, String) {
    if run_entries >= 8 && !delay_disabled {
        return (
            BottleneckSeverity::Critical,
            format!("{run_entries} startup Run entries + login delay active"),
        );
    }
    if run_entries >= 4 && !delay_disabled {
        return (
            BottleneckSeverity::Warning,
            format!("{run_entries} startup Run entries + login delay active"),
        );
    }
    let delay_note = if delay_disabled {
        "delay disabled"
    } else {
        "delay default"
    };
    (
        BottleneckSeverity::Healthy,
        format!("{run_entries} startup Run entries; {delay_note}"),
    )
}
