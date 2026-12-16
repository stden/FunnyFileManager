//! Purpose: Small numeric, GUID, NTFS, `SysMain`, and registry helpers for bottlenecks.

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

pub(super) fn find_guid(output: &str) -> Option<&str> {
    output
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '{' | '}' | '(' | ')'))
        .find(|token| is_guid(token))
}

fn is_guid(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(idx, &byte)| match idx {
        8 | 13 | 18 | 23 => byte == b'-',
        _ => byte.is_ascii_hexdigit(),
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

/// Extracts a `REG_DWORD` value from `reg.exe query` output.
#[must_use]
pub(super) fn parse_reg_dword(stdout: &str, value_name: &str) -> Option<u32> {
    for line in stdout.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() != Some(value_name) || parts.next() != Some("REG_DWORD") {
            continue;
        }
        let raw = parts.next()?;
        if let Some(hex) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
            return u32::from_str_radix(hex, 16).ok();
        }
        return raw.parse::<u32>().ok();
    }
    None
}

/// Evaluates `fsutil behavior query disablelastaccess` output.
#[must_use]
pub(super) fn classify_ntfs_last_access(stdout: &str) -> (BottleneckSeverity, String) {
    let Some(code) = parse_last_digit(stdout) else {
        return (
            BottleneckSeverity::Unknown,
            "Unable to query NTFS DisableLastAccess".to_owned(),
        );
    };
    if matches!(code, 1 | 3) {
        (
            BottleneckSeverity::Healthy,
            format!("Last-access writes disabled (mode {code})"),
        )
    } else {
        (
            BottleneckSeverity::Warning,
            format!("Last-access writes enabled (mode {code})"),
        )
    }
}

/// Evaluates `sc query SysMain` output.
#[must_use]
pub(super) fn classify_sysmain(stdout: &str) -> (BottleneckSeverity, String) {
    let upper = stdout.to_ascii_uppercase();
    if upper.contains("RUNNING") {
        (
            BottleneckSeverity::Warning,
            "SysMain service RUNNING (extra background disk I/O)".to_owned(),
        )
    } else if upper.contains("STOPPED") {
        (
            BottleneckSeverity::Healthy,
            "SysMain service stopped".to_owned(),
        )
    } else {
        (
            BottleneckSeverity::Unknown,
            "SysMain service state unavailable".to_owned(),
        )
    }
}
