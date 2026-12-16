//! Purpose: Unit tests for bottleneck diagnostic parsers and temp cleanup helpers.

use std::fs;

use super::parse::{
    classify_cpu, classify_disk_and_temp, classify_memory, classify_power_plan, classify_startup,
    BALANCED_GUID, HIGH_PERF_GUID, POWER_SAVER_GUID,
};
use super::parse_helpers::{
    classify_ntfs_last_access, classify_sysmain, count_reg_values, parse_reg_dword,
};
use super::temp_clean::{clean_temp_dir, measure_dir_bytes};
use crate::models::win_bottlenecks::BottleneckSeverity;

#[test]
fn power_plan_classifier_distinguishes_saver_balanced_and_high_perf() {
    assert_eq!(
        classify_power_plan(&format!("Power Scheme GUID: {POWER_SAVER_GUID}")).0,
        BottleneckSeverity::Critical
    );
    assert_eq!(
        classify_power_plan(&format!("Power Scheme GUID: {BALANCED_GUID}")).0,
        BottleneckSeverity::Warning
    );
    assert_eq!(
        classify_power_plan(&format!("Power Scheme GUID: {HIGH_PERF_GUID}")).0,
        BottleneckSeverity::Healthy
    );
    assert_eq!(
        classify_power_plan("no guid").0,
        BottleneckSeverity::Unknown
    );
}

#[test]
fn disk_and_temp_classifier_flags_low_space_and_large_temp() {
    let gib = 1024 * 1024 * 1024;
    let mib = 1024 * 1024;
    assert_eq!(
        classify_disk_and_temp(10 * gib, 200 * gib, 10 * mib).0,
        BottleneckSeverity::Critical
    );
    assert_eq!(
        classify_disk_and_temp(100 * gib, 200 * gib, 300 * mib).0,
        BottleneckSeverity::Warning
    );
    assert_eq!(
        classify_disk_and_temp(100 * gib, 200 * gib, 50 * mib).0,
        BottleneckSeverity::Healthy
    );
}

#[test]
fn memory_and_cpu_classifiers_cover_all_thresholds() {
    let gib = 1024 * 1024 * 1024;
    assert_eq!(
        classify_memory(9 * gib, 10 * gib, true, Some("chrome.exe")).0,
        BottleneckSeverity::Critical
    );
    assert_eq!(
        classify_memory(4 * gib, 10 * gib, false, None).0,
        BottleneckSeverity::Warning
    );
    assert_eq!(
        classify_memory(4 * gib, 10 * gib, true, None).0,
        BottleneckSeverity::Healthy
    );
    assert_eq!(
        classify_cpu(85.0, true, Some("rustc.exe")).0,
        BottleneckSeverity::Critical
    );
    assert_eq!(
        classify_cpu(20.0, false, None).0,
        BottleneckSeverity::Warning
    );
    assert_eq!(
        classify_cpu(20.0, true, None).0,
        BottleneckSeverity::Healthy
    );
}

#[test]
fn startup_ntfs_sysmain_and_registry_parsers_cover_all_states() {
    assert_eq!(classify_startup(8, false).0, BottleneckSeverity::Critical);
    assert_eq!(classify_startup(4, false).0, BottleneckSeverity::Warning);
    assert_eq!(classify_startup(8, true).0, BottleneckSeverity::Healthy);

    assert_eq!(
        classify_ntfs_last_access("DisableLastAccess = 2  (System Managed, Disabled)").0,
        BottleneckSeverity::Warning
    );
    assert_eq!(
        classify_ntfs_last_access("DisableLastAccess = 1  (User Managed, Disabled)").0,
        BottleneckSeverity::Healthy
    );
    assert_eq!(
        classify_ntfs_last_access("unrecognized").0,
        BottleneckSeverity::Unknown
    );

    assert_eq!(
        classify_sysmain("        STATE              : 4  RUNNING").0,
        BottleneckSeverity::Warning
    );
    assert_eq!(
        classify_sysmain("        STATE              : 1  STOPPED").0,
        BottleneckSeverity::Healthy
    );
    assert_eq!(classify_sysmain("").0, BottleneckSeverity::Unknown);

    let reg = "\r\nHKEY_CURRENT_USER\\Run\r\n    One    REG_SZ    a.exe\r\n    Flag    REG_DWORD    0x0\r\n";
    assert_eq!(count_reg_values(reg), 2);
    assert_eq!(parse_reg_dword(reg, "Flag"), Some(0));
}

#[test]
fn temp_clean_measures_and_removes_files_without_failing() {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("a.tmp"), vec![1_u8; 64]).expect("write file");
    let sub = dir.path().join("sub");
    fs::create_dir(&sub).expect("mkdir");
    fs::write(sub.join("b.tmp"), vec![2_u8; 36]).expect("write sub");

    assert_eq!(measure_dir_bytes(dir.path(), 100), 100);
    let freed = clean_temp_dir(dir.path()).expect("clean");
    assert_eq!(freed, 100);
    assert_eq!(measure_dir_bytes(dir.path(), 100), 0);
}
