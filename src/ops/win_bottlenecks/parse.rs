//! Purpose: Pure parsers and classifiers for Windows performance bottlenecks.

use super::parse_helpers::{format_gib, tenths_percent};
use super::types::{
    BackgroundApps, Diagnosis, DiskCapacity, GameMode, MemoryUsage, PowerScheme, ThrottleCap,
};
use crate::models::win_bottlenecks::BottleneckSeverity;
use crate::values::entry::FileSize;

const GIB: u64 = 1024 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;

/// Evaluates `powercfg /getactivescheme` output and optional Balanced AC throttle percentage.
#[must_use]
pub(super) fn classify_power_plan_with_throttle(
    output: &str,
    ac_throttle_max: Option<ThrottleCap>,
) -> Diagnosis {
    let Some(scheme) = PowerScheme::parse(output) else {
        return Diagnosis::new(
            BottleneckSeverity::Unknown,
            "Unable to read active power plan",
        );
    };
    match scheme {
        PowerScheme::PowerSaver => Diagnosis::new(
            BottleneckSeverity::Critical,
            "Power Saver plan throttles CPU clock",
        ),
        PowerScheme::Balanced if ac_throttle_max.is_some_and(ThrottleCap::is_full) => {
            Diagnosis::new(
                BottleneckSeverity::Healthy,
                "Balanced plan (AC max processor state 100%)",
            )
        }
        PowerScheme::Balanced => Diagnosis::new(
            BottleneckSeverity::Warning,
            "Balanced plan may throttle bursts",
        ),
        PowerScheme::HighOrUltimate => Diagnosis::new(
            BottleneckSeverity::Healthy,
            "High/Ultimate Performance plan active",
        ),
        PowerScheme::Custom(guid) => Diagnosis::new(
            BottleneckSeverity::Healthy,
            format!("Custom power scheme ({guid})"),
        ),
    }
}

/// Evaluates `powercfg /getactivescheme` output without querying processor cap overrides.
#[cfg(test)]
#[must_use]
pub(super) fn classify_power_plan(output: &str) -> Diagnosis {
    classify_power_plan_with_throttle(output, None)
}

/// Evaluates system drive free space and `%TEMP%` size.
#[must_use]
pub(super) fn classify_disk_and_temp(
    capacity: Option<DiskCapacity>,
    temp_size: FileSize,
) -> Diagnosis {
    let temp_bytes = temp_size.bytes();
    let temp_mb = temp_bytes / MIB;
    let Some(cap) = capacity.filter(|cap| cap.total.bytes() > 0) else {
        let severity = if temp_bytes >= 256 * MIB {
            BottleneckSeverity::Warning
        } else {
            BottleneckSeverity::Unknown
        };
        return Diagnosis::new(
            severity,
            format!("Drive space unavailable; {temp_mb} MiB in %TEMP%"),
        );
    };
    classify_known_disk(cap, temp_bytes, temp_mb)
}

fn classify_known_disk(cap: DiskCapacity, temp_bytes: u64, temp_mb: u64) -> Diagnosis {
    let free_bytes = cap.free.bytes();
    let free_pct = tenths_percent(free_bytes, cap.total.bytes());
    let free_gb = format_gib(free_bytes);
    if free_pct < 100 || free_bytes < 15 * GIB {
        return Diagnosis::new(
            BottleneckSeverity::Critical,
            format!("{free_gb} GiB free ({temp_mb} MiB in %TEMP%)"),
        );
    }
    if free_pct < 200 || temp_bytes >= 256 * MIB {
        return Diagnosis::new(
            BottleneckSeverity::Warning,
            format!("{free_gb} GiB free; {temp_mb} MiB in %TEMP%"),
        );
    }
    Diagnosis::new(
        BottleneckSeverity::Healthy,
        format!("{free_gb} GiB free; {temp_mb} MiB in %TEMP%"),
    )
}

/// Evaluates RAM usage and whether Windows background apps are disabled.
#[must_use]
pub(super) fn classify_memory(
    memory: Option<MemoryUsage>,
    bg_apps: BackgroundApps,
    top_proc: Option<&str>,
) -> Diagnosis {
    let Some(mem) = memory.filter(|m| m.total.bytes() > 0) else {
        return Diagnosis::new(BottleneckSeverity::Unknown, "RAM usage unavailable");
    };
    let used_pct = tenths_percent(mem.used.bytes(), mem.total.bytes()) / 10;
    let top_note = top_proc.map_or_else(String::new, |name| format!("; top: {name}"));
    if used_pct >= 85 {
        return Diagnosis::new(
            BottleneckSeverity::Critical,
            format!("{used_pct}% RAM used{top_note}"),
        );
    }
    if used_pct >= 75 || bg_apps == BackgroundApps::Enabled {
        let bg = match bg_apps {
            BackgroundApps::Disabled => "bg apps off",
            BackgroundApps::Enabled => "background apps enabled",
        };
        return Diagnosis::new(
            BottleneckSeverity::Warning,
            format!("{used_pct}% RAM used; {bg}{top_note}"),
        );
    }
    Diagnosis::new(
        BottleneckSeverity::Healthy,
        format!("{used_pct}% RAM used; background apps limited{top_note}"),
    )
}

/// Evaluates live CPU utilization and Game Mode foreground scheduling status.
#[must_use]
pub(super) fn classify_cpu(
    cpu_pct: Option<f64>,
    game_mode: GameMode,
    top_proc: Option<&str>,
) -> Diagnosis {
    let Some(cpu_pct) = cpu_pct else {
        return Diagnosis::new(BottleneckSeverity::Unknown, "CPU load unavailable");
    };
    let top_note = top_proc.map_or_else(String::new, |name| format!("; top: {name}"));
    if cpu_pct >= 80.0 {
        return Diagnosis::new(
            BottleneckSeverity::Critical,
            format!("CPU {cpu_pct:.0}% load{top_note}"),
        );
    }
    if cpu_pct >= 60.0 || game_mode == GameMode::Off {
        let gm = match game_mode {
            GameMode::On => "Game Mode on",
            GameMode::Off => "Game Mode off",
        };
        return Diagnosis::new(
            BottleneckSeverity::Warning,
            format!("CPU {cpu_pct:.0}% load; {gm}{top_note}"),
        );
    }
    Diagnosis::new(
        BottleneckSeverity::Healthy,
        format!("CPU {cpu_pct:.0}% load; Game Mode on{top_note}"),
    )
}
