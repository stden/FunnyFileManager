//! Purpose: Unit tests for bottleneck diagnostic parsers and helpers.

use super::parse::{
    classify_cpu, classify_disk_and_temp, classify_memory, classify_power_plan,
    classify_power_plan_with_throttle,
};
use super::parse_helpers::{
    classify_ntfs_last_access, classify_startup, classify_sysmain, count_reg_values,
    parse_ac_power_index, parse_reg_dword,
};
use super::types::{
    BackgroundApps, DiskCapacity, GameMode, MemoryUsage, StartupDelay, ThrottleCap, BALANCED_GUID,
    HIGH_PERF_GUID, POWER_SAVER_GUID, ULTIMATE_PERF_GUID,
};
use crate::models::win_bottlenecks::BottleneckSeverity as Sev;
use crate::values::entry::FileSize;

fn sz(bytes: u64) -> FileSize {
    FileSize::from_bytes(bytes)
}

fn disk(free: u64, total: u64) -> DiskCapacity {
    DiskCapacity {
        free: sz(free),
        total: sz(total),
    }
}

fn mem(used: u64, total: u64) -> MemoryUsage {
    MemoryUsage {
        used: sz(used),
        total: sz(total),
    }
}

#[test]
fn power_plan_classifier_distinguishes_saver_balanced_and_high_perf() {
    for (input, expected) in [
        (
            format!("Power Scheme GUID: {POWER_SAVER_GUID}"),
            Sev::Critical,
        ),
        (format!("Power Scheme GUID: {BALANCED_GUID}"), Sev::Warning),
        (format!("Power Scheme GUID: {HIGH_PERF_GUID}"), Sev::Healthy),
        (
            format!("Power Scheme GUID: {ULTIMATE_PERF_GUID}"),
            Sev::Healthy,
        ),
        ("no guid".to_owned(), Sev::Unknown),
    ] {
        assert_eq!(classify_power_plan(&input).severity, expected);
    }
    let balanced = format!("Power Scheme GUID: {BALANCED_GUID}");
    let capped = classify_power_plan_with_throttle(&balanced, Some(ThrottleCap::new(100)));
    assert_eq!(capped.severity, Sev::Healthy);
}

#[test]
fn disk_and_temp_classifier_flags_low_space_and_large_temp() {
    let (gib, mib) = (1024 * 1024 * 1024, 1024 * 1024);
    for (cap, temp, expected) in [
        (Some(disk(10 * gib, 200 * gib)), 10 * mib, Sev::Critical),
        (Some(disk(100 * gib, 200 * gib)), 300 * mib, Sev::Warning),
        (Some(disk(100 * gib, 200 * gib)), 50 * mib, Sev::Healthy),
        (None, 50 * mib, Sev::Unknown),
        (None, 300 * mib, Sev::Warning),
    ] {
        assert_eq!(classify_disk_and_temp(cap, sz(temp)).severity, expected);
    }
}

#[test]
fn memory_and_cpu_classifiers_cover_all_thresholds() {
    let gib = 1024 * 1024 * 1024;
    for (usage, bg, top, expected) in [
        (
            Some(mem(9 * gib, 10 * gib)),
            BackgroundApps::Disabled,
            Some("chrome.exe"),
            Sev::Critical,
        ),
        (
            Some(mem(4 * gib, 10 * gib)),
            BackgroundApps::Enabled,
            None,
            Sev::Warning,
        ),
        (
            Some(mem(4 * gib, 10 * gib)),
            BackgroundApps::Disabled,
            None,
            Sev::Healthy,
        ),
        (None, BackgroundApps::Disabled, None, Sev::Unknown),
    ] {
        assert_eq!(classify_memory(usage, bg, top).severity, expected);
    }
}

#[test]
fn cpu_classifier_covers_all_thresholds() {
    for (pct, gm, top, expected) in [
        (Some(85.0), GameMode::On, Some("rustc.exe"), Sev::Critical),
        (Some(20.0), GameMode::Off, None, Sev::Warning),
        (Some(20.0), GameMode::On, None, Sev::Healthy),
        (None, GameMode::On, None, Sev::Unknown),
    ] {
        assert_eq!(classify_cpu(pct, gm, top).severity, expected);
    }
}

#[test]
fn startup_ntfs_and_sysmain_parsers_cover_all_states() {
    for (runs, delay, expected) in [
        (8, StartupDelay::Default, Sev::Critical),
        (4, StartupDelay::Default, Sev::Warning),
        (8, StartupDelay::Disabled, Sev::Healthy),
    ] {
        assert_eq!(classify_startup(runs, delay).severity, expected);
    }
    for (out, expected) in [
        (
            "DisableLastAccess = 2  (System Managed, Disabled)",
            Sev::Warning,
        ),
        (
            "DisableLastAccess = 1  (User Managed, Disabled)",
            Sev::Healthy,
        ),
        ("unrecognized", Sev::Unknown),
    ] {
        assert_eq!(classify_ntfs_last_access(out).severity, expected);
    }
    for (out, expected) in [
        ("        STATE              : 4  RUNNING", Sev::Warning),
        ("        STATE              : 1  STOPPED", Sev::Healthy),
        ("        STATE              : 3  STOP_PENDING", Sev::Healthy),
        ("", Sev::Unknown),
    ] {
        assert_eq!(classify_sysmain(out).severity, expected);
    }
}

#[test]
fn power_index_and_reg_parsers_extract_expected_values() {
    assert_eq!(
        parse_ac_power_index("Power Setting GUID:\n    Current AC Power Setting Index: 0x00000064"),
        Some(ThrottleCap::new(100))
    );
    assert_eq!(
        parse_ac_power_index("Min: 0x0\nMax: 0x64\nNetz: 0x50\nAkku: 0x32"),
        Some(ThrottleCap::new(80))
    );
    let reg = "\r\nHKEY_CURRENT_USER\\Run\r\n    One    REG_SZ    a.exe\r\n    Flag    REG_DWORD    0x0\r\n";
    assert_eq!(count_reg_values(reg), 2);
    assert_eq!(parse_reg_dword(reg, "Flag"), Some(0));
}

#[test]
fn custom_scheme_and_warning_details_explain_active_settings() {
    let custom = "12345678-9abc-def0-1234-56789abcdef0";
    assert_eq!(
        classify_power_plan(custom).detail,
        format!("Custom power scheme ({custom})")
    );
    let mem_d = classify_memory(Some(mem(80, 100)), BackgroundApps::Disabled, None).detail;
    assert!(mem_d.contains("bg apps off"));
    let cpu_d = classify_cpu(Some(65.0), GameMode::On, None).detail;
    assert!(cpu_d.contains("Game Mode on"));
    assert!(classify_startup(1, StartupDelay::Default)
        .detail
        .contains("delay default"));
    assert_eq!(super::parse_helpers::tenths_percent(1, 0), 0);
}

#[test]
fn registry_values_accept_decimal_and_require_the_named_dword() {
    assert_eq!(parse_reg_dword("Flag REG_DWORD 27", "Flag"), Some(27));
    assert_eq!(parse_reg_dword("Other REG_DWORD 5", "Flag"), None);
    assert_eq!(parse_reg_dword("Flag REG_SZ 5", "Flag"), None);
}
