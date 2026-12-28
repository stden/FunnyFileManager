//! Purpose: Small numeric, GUID, NTFS, `SysMain`, and registry helpers for bottlenecks.

use super::types::{Diagnosis, StartupDelay, SysMainState, ThrottleCap};
use crate::models::win_bottlenecks::BottleneckSeverity;

pub(super) fn tenths_percent(numerator: u64, denominator: u64) -> u64 {
    if denominator == 0 {
        return 0;
    }
    let scaled = u128::from(numerator).saturating_mul(1000);
    let half = u128::from(denominator) / 2;
    let tenths = (scaled.saturating_add(half) / u128::from(denominator)).min(1000);
    u64::try_from(tenths).unwrap_or(1000)
}

pub(super) fn format_gib(bytes: u64) -> String {
    let half = 1_u128 << 29;
    let tenths = (u128::from(bytes).saturating_mul(10).saturating_add(half)) >> 30;
    format!("{}.{}", tenths / 10, tenths % 10)
}

pub(super) fn parse_last_digit(output: &str) -> Option<u32> {
    output.split_whitespace().rev().find_map(|tok| {
        tok.trim_matches(|ch: char| !ch.is_ascii_digit())
            .parse()
            .ok()
    })
}

/// Counts registry value lines printed by `reg.exe query`.
#[must_use]
pub(super) fn count_reg_values(stdout: &str) -> usize {
    stdout
        .lines()
        .filter(|line| line.contains("    REG_"))
        .count()
}

fn parse_hex_u32(raw: &str) -> Option<u32> {
    raw.strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
}

/// Extracts Current AC Power Setting Index from `powercfg /query` output.
#[must_use]
pub(super) fn parse_ac_power_index(stdout: &str) -> Option<ThrottleCap> {
    let mut hex_values = Vec::new();
    for line in stdout.lines() {
        let Some(value) = line.split_whitespace().last().and_then(parse_hex_u32) else {
            continue;
        };
        if line
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .any(|word| word == "AC")
        {
            return Some(ThrottleCap::new(value));
        }
        hex_values.push(value);
    }
    hex_values
        .len()
        .checked_sub(2)
        .and_then(|idx| hex_values.get(idx).copied())
        .map(ThrottleCap::new)
}

/// Extracts a `REG_DWORD` value from `reg.exe query` output.
#[must_use]
pub(super) fn parse_reg_dword(stdout: &str, value_name: &str) -> Option<u32> {
    for line in stdout.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() != Some(value_name) || parts.next() != Some("REG_DWORD") {
            continue;
        }
        let raw = parts.next()?;
        return parse_hex_u32(raw).or_else(|| raw.parse::<u32>().ok());
    }
    None
}

/// Evaluates combined Run key startup entries and Explorer startup serialization delay.
#[must_use]
pub(super) fn classify_startup(run_entries: usize, delay: StartupDelay) -> Diagnosis {
    if run_entries >= 8 && delay == StartupDelay::Default {
        return Diagnosis::new(
            BottleneckSeverity::Critical,
            format!("{run_entries} startup Run entries + login delay active"),
        );
    }
    if run_entries >= 4 && delay == StartupDelay::Default {
        return Diagnosis::new(
            BottleneckSeverity::Warning,
            format!("{run_entries} startup Run entries + login delay active"),
        );
    }
    let delay_note = match delay {
        StartupDelay::Disabled => "delay disabled",
        StartupDelay::Default => "delay default",
    };
    Diagnosis::new(
        BottleneckSeverity::Healthy,
        format!("{run_entries} startup Run entries; {delay_note}"),
    )
}

/// Evaluates `fsutil behavior query disablelastaccess` output.
#[must_use]
pub(super) fn classify_ntfs_last_access(stdout: &str) -> Diagnosis {
    let Some(code) = parse_last_digit(stdout) else {
        return Diagnosis::new(
            BottleneckSeverity::Unknown,
            "Unable to query NTFS DisableLastAccess",
        );
    };
    if matches!(code, 1 | 3) {
        Diagnosis::new(
            BottleneckSeverity::Healthy,
            format!("Last-access writes disabled (mode {code})"),
        )
    } else {
        Diagnosis::new(
            BottleneckSeverity::Warning,
            format!("Last-access writes enabled (mode {code})"),
        )
    }
}

/// Evaluates `sc query SysMain` output.
#[must_use]
pub(super) fn classify_sysmain(stdout: &str) -> Diagnosis {
    match SysMainState::parse(stdout) {
        SysMainState::StopPending => {
            Diagnosis::new(BottleneckSeverity::Healthy, "SysMain service stopping")
        }
        SysMainState::Running => Diagnosis::new(
            BottleneckSeverity::Warning,
            "SysMain service RUNNING (extra background disk I/O)",
        ),
        SysMainState::Stopped => {
            Diagnosis::new(BottleneckSeverity::Healthy, "SysMain service stopped")
        }
        SysMainState::Unknown => Diagnosis::new(
            BottleneckSeverity::Unknown,
            "SysMain service state unavailable",
        ),
    }
}
