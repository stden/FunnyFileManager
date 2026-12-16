//! Purpose: Unit tests for live Windows bottleneck probe orchestration and command construction.

use super::*;
use std::cell::RefCell;
use std::os::windows::process::ExitStatusExt;
use std::process::ExitStatus;

fn output(code: u32, stdout: &str, stderr: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }
}

#[test]
fn probe_all_returns_seven_findings_in_catalog_order() {
    let findings = probe_all(&|program, _| match program {
        "powercfg.exe" => Ok(output(0, super::super::parse::BALANCED_GUID, "")),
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
        return Ok(output(1062, "", ""));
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
        fix_one(id, &runner).expect("fix succeeds");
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

#[test]
fn system_runner_executes_read_only_command() {
    let out = run_system("cmd.exe", &["/d", "/c", "echo", "bottleneck-ok"]).expect("cmd");
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "bottleneck-ok");
}
