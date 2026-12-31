//! Purpose: Check Windows command construction and result handling without changing system settings.

use super::*;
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

fn missing_program(_: &str, _: &[&str]) -> io::Result<Output> {
    Err(io::Error::from(io::ErrorKind::NotFound))
}

#[test]
fn power_probes_handle_success_command_failure_and_missing_program() {
    let active = probe(OptimizationId::PowerPlan, |program, args| {
        assert_eq!(program, "powercfg.exe");
        assert_eq!(args, ["/getactivescheme"]);
        Ok(output(0, HIGH_PERFORMANCE_GUID, ""))
    });
    assert_eq!(active, OptimizationStatus::Optimized);
    assert_eq!(
        probe(OptimizationId::PowerPlan, |_, _| Ok(output(1, "", ""))),
        OptimizationStatus::Unknown,
    );
    assert_eq!(
        probe(OptimizationId::PowerPlan, missing_program),
        OptimizationStatus::Unknown,
    );
}

#[test]
fn registry_probes_distinguish_missing_values_and_execution_errors() {
    let id = OptimizationId::GameMode;
    let spec = reg_spec(id).expect("registry-backed optimization");
    let active = probe(id, |program, args| {
        assert_eq!(program, "reg.exe");
        assert_eq!(args, ["query", spec.key, "/v", spec.value]);
        Ok(output(0, "AutoGameModeEnabled REG_DWORD 0x1", ""))
    });
    assert_eq!(active, OptimizationStatus::Optimized);
    assert_eq!(
        probe(id, |_, _| Ok(output(1, "", "value not found"))),
        OptimizationStatus::Default,
    );
    assert_eq!(probe(id, missing_program), OptimizationStatus::Unknown);
}

#[test]
fn changing_power_plan_uses_the_high_performance_and_balanced_presets() {
    apply(OptimizationId::PowerPlan, |program, args| {
        assert_eq!(program, "powercfg.exe");
        assert_eq!(args, ["/setactive", HIGH_PERFORMANCE_GUID]);
        Ok(output(0, "", ""))
    })
    .expect("apply succeeds");
    revert(OptimizationId::PowerPlan, |program, args| {
        assert_eq!(program, "powercfg.exe");
        assert_eq!(args, ["/setactive", BALANCED_GUID]);
        Ok(output(0, "", ""))
    })
    .expect("revert succeeds");
}

#[test]
fn registry_changes_write_the_optimized_and_default_values() {
    let id = OptimizationId::MenuShowDelay;
    let spec = reg_spec(id).expect("registry-backed optimization");
    apply(id, |program, args| {
        assert_eq!(program, "reg.exe");
        assert_eq!(
            args,
            ["add", spec.key, "/v", spec.value, "/t", "REG_SZ", "/d", "50", "/f"]
        );
        Ok(output(0, "", ""))
    })
    .expect("apply succeeds");
    revert(id, |program, args| {
        assert_eq!(program, "reg.exe");
        assert_eq!(
            args,
            ["add", spec.key, "/v", spec.value, "/t", "REG_SZ", "/d", "400", "/f"]
        );
        Ok(output(0, "", ""))
    })
    .expect("revert succeeds");
}

#[test]
fn unsuccessful_changes_report_command_output_or_status() {
    for (stdout, stderr, expected) in [
        ("unexpected", " access denied ", "access denied"),
        (" no permission ", "", "no permission"),
        ("", "", "powercfg.exe exited with status"),
    ] {
        let error = apply(OptimizationId::PowerPlan, |_, _| {
            Ok(output(1, stdout, stderr))
        })
        .expect_err("the command fails");
        assert!(error.to_string().starts_with(expected));
    }
    let error = apply(OptimizationId::PowerPlan, missing_program).expect_err("missing command");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[cfg(windows)]
#[test]
fn system_runner_launches_a_read_only_command() {
    let result = run_system("cmd.exe", &["/d", "/c", "echo", "ffm-probe"]).expect("cmd.exe");
    assert!(result.status.success());
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "ffm-probe");
}
