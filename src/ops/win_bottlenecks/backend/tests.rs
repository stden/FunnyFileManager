//! Purpose: Unit tests for live Windows bottleneck probe orchestration and command construction.

#[cfg(windows)]
mod tuned_host;

use super::*;
#[cfg(windows)]
use crate::models::win_bottlenecks::BottleneckSeverity;
use std::cell::RefCell;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::process::ExitStatus;

fn output(code: u32, stdout: &str, stderr: &str) -> Output {
    #[cfg(unix)]
    let code = i32::try_from(code).unwrap() << 8;
    Output {
        status: ExitStatus::from_raw(code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }
}

#[cfg(windows)]
#[test]
fn probe_all_returns_seven_findings_in_catalog_order() {
    let findings = probe_all(&|program, _| match program {
        "powercfg.exe" => Ok(output(0, super::super::types::BALANCED_GUID, "")),
        "reg.exe" => Ok(output(0, "GlobalUserDisabled REG_DWORD 0x0", "")),
        "fsutil.exe" => Ok(output(0, "DisableLastAccess = 2", "")),
        "sc.exe" => Ok(output(0, "STATE : 4 RUNNING", "")),
        _ => Ok(output(1, "", "")),
    });
    let ids: Vec<BottleneckId> = findings.iter().map(|f| f.id).collect();
    assert_eq!(ids, BottleneckId::ALL);
}

fn mock_fix_runner(
    calls: &RefCell<Vec<String>>,
    program: &str,
    args: &[&str],
) -> io::Result<Output> {
    calls
        .borrow_mut()
        .push(format!("{program} {}", args.join(" ")));
    if program == "powercfg.exe"
        && args.first() == Some(&"/setactive")
        && args.get(1) == Some(&HIGH_PERF_GUID)
    {
        return Ok(output(1, "", "plan missing"));
    }
    if program == "sc.exe" && args.first() == Some(&"stop") {
        return Ok(output(if cfg!(windows) { 1062 } else { 0 }, "", ""));
    }
    Ok(output(0, "", ""))
}

#[test]
fn fix_one_constructs_expected_registry_power_fsutil_and_sc_commands() {
    let calls = RefCell::new(Vec::new());
    let runner = |program: &str, args: &[&str]| mock_fix_runner(&calls, program, args);
    for id in [
        BottleneckId::PowerThrottling,
        BottleneckId::MemoryPressure,
        BottleneckId::CpuContention,
        BottleneckId::StartupBloat,
        BottleneckId::NtfsLastAccess,
        BottleneckId::SysMainDiskIo,
    ] {
        fix_one(id, std::path::Path::new(""), &runner).expect("fix succeeds");
    }
    let recorded = calls.borrow();
    for needle in [
        "PROCTHROTTLEMAX 100",
        "GlobalUserDisabled",
        "AutoGameModeEnabled",
        "StartupDelayInMSec",
        "disablelastaccess 1",
        "config SysMain start= demand",
    ] {
        assert!(
            recorded.iter().any(|c| c.contains(needle)),
            "missing {needle}"
        );
    }
}

#[cfg(windows)]
#[test]
fn system_runner_executes_read_only_command() {
    let out = run_system("cmd.exe", &["/d", "/c", "echo", "bottleneck-ok"]).expect("cmd");
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "bottleneck-ok");
}

#[test]
fn missing_tools_and_exit_failures_propagate_diagnostics() {
    let missing = fix_one(
        BottleneckId::NtfsLastAccess,
        std::path::Path::new(""),
        &|_, _| Err(io::ErrorKind::NotFound.into()),
    )
    .unwrap_err();
    assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    for (out, err, expected) in [
        ("extra context", " denied ", "denied"),
        (" not found ", "", "not found"),
        ("", "", "fsutil.exe exited with status"),
    ] {
        let error = fix_one(
            BottleneckId::NtfsLastAccess,
            std::path::Path::new(""),
            &|_, _| Ok(output(1, out, err)),
        )
        .unwrap_err();
        assert!(error.to_string().starts_with(expected));
    }
}

#[test]
fn a_supported_power_scheme_needs_no_fallback() {
    let calls = RefCell::new(Vec::new());
    fix_one(
        BottleneckId::PowerThrottling,
        std::path::Path::new(""),
        &|program, args| {
            calls
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            Ok(output(0, "", ""))
        },
    )
    .unwrap();
    assert_eq!(
        *calls.borrow(),
        [format!("powercfg.exe /setactive {HIGH_PERF_GUID}")]
    );
}

#[test]
fn stopping_a_service_propagates_errors_except_already_stopped() {
    let error = fix_one(
        BottleneckId::SysMainDiskIo,
        std::path::Path::new(""),
        &|_, args| {
            if args[0] == "stop" {
                Ok(output(1, "", "stop failed"))
            } else {
                Ok(output(0, "", ""))
            }
        },
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "stop failed");
}

#[cfg(windows)]
#[test]
fn balanced_plan_with_full_ac_throttle_and_missing_game_mode_are_healthy() {
    let findings = probe_all(&|program, args| match program {
        "powercfg.exe" if args == ["/getactivescheme"] => {
            Ok(output(0, super::super::types::BALANCED_GUID, ""))
        }
        "powercfg.exe" => Ok(output(0, "Current AC Power Setting Index: 0x00000064", "")),
        _ => Ok(output(1, "", "")),
    });
    assert_eq!(findings[0].severity, BottleneckSeverity::Healthy);
    let on =
        super::super::backend_probes::probe_cpu(Some(10.0), &[], &|_, _| Ok(output(1, "", "")));
    assert_eq!(on.severity, BottleneckSeverity::Healthy);
    assert!(on.detail.contains("Game Mode on"), "{}", on.detail);
    let off = super::super::backend_probes::probe_cpu(Some(10.0), &[], &|_, _| {
        Ok(output(0, "AutoGameModeEnabled REG_DWORD 0x0", ""))
    });
    assert_eq!(off.severity, BottleneckSeverity::Warning);
    assert!(off.detail.contains("Game Mode off"), "{}", off.detail);
}
