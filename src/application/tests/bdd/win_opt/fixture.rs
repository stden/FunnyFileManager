//! Purpose: Raw `powercfg`/`reg` output fixtures and outcome runners for `win_opt` BDD.

use std::io;
use std::process::{ExitStatus, Output};

use crate::models::win_opt::{OptimizationId, OptimizationStatus};
use crate::ops::win_opt;

#[derive(Default)]
pub(in crate::application::tests::bdd) struct Fixture {
    pub statuses: Vec<OptimizationStatus>,
}

impl Fixture {
    pub(super) fn from_raw_profile(profile: &str) -> Self {
        let statuses = OptimizationId::ALL
            .iter()
            .map(|&id| {
                win_opt::bdd_probe_with_runner(id, |prog, args| raw_probe(profile, prog, args))
            })
            .collect();
        Self { statuses }
    }

    pub(super) fn status_for(&self, id: OptimizationId) -> OptimizationStatus {
        OptimizationId::ALL
            .iter()
            .position(|&item| item == id)
            .and_then(|idx| self.statuses.get(idx).copied())
            .unwrap_or_default()
    }
}

fn raw_probe(profile: &str, prog: &str, args: &[&str]) -> io::Result<Output> {
    if prog == "powercfg.exe" {
        return match profile {
            "optimized" => Ok(out(
                0,
                "Power Scheme GUID: e9a42b02-d5df-448d-aa00-03f14749eb61  (Ultimate)",
            )),
            "default" => Ok(out(
                0,
                "Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)",
            )),
            "powercfg-fail" => Ok(out(1, "")),
            _ => Err(io::Error::new(io::ErrorKind::NotFound, "no powercfg")),
        };
    }
    let value = args.get(3).copied().unwrap_or("");
    raw_reg_probe(profile, value)
}

fn raw_reg_probe(profile: &str, value: &str) -> io::Result<Output> {
    if profile == "optimized" {
        return match value {
            "AutoGameModeEnabled" => Ok(out(0, "    AutoGameModeEnabled    REG_DWORD    0x1")),
            "MinAnimate" => Ok(out(0, "    MinAnimate    REG_SZ    0")),
            "VisualFXSetting" => Ok(out(0, "    VisualFXSetting    REG_DWORD    2")),
            "MenuShowDelay" => Ok(out(0, "    MenuShowDelay    REG_SZ    50")),
            "HwSchMode" => Err(io::Error::new(io::ErrorKind::NotFound, "missing reg")),
            // EnableTransparency and other absent values return non-zero.
            _ => Ok(out(1, "")),
        };
    }
    match value {
        "AutoGameModeEnabled" => Ok(out(0, "    OtherValue    REG_DWORD    0x0")),
        "MinAnimate" => Ok(out(0, "    MinAnimate    REG_SZ    1")),
        "MenuShowDelay" => Ok(out(0, "    MenuShowDelay    REG_SZ    invalid")),
        _ => Ok(out(0, "")),
    }
}

pub(super) fn run_all_raw_mutations() {
    let ok_runner = |_prog: &str, _args: &[&str]| Ok(out(0, ""));
    let err_runner = |_prog: &str, _args: &[&str]| Ok(out(5, "access denied"));
    for id in OptimizationId::ALL {
        assert!(win_opt::bdd_apply_with_runner(id, ok_runner).is_ok());
        assert!(win_opt::bdd_revert_with_runner(id, ok_runner).is_ok());
        assert!(win_opt::bdd_apply_with_runner(id, err_runner).is_err());
        assert!(win_opt::bdd_revert_with_runner(id, err_runner).is_err());
    }
}

pub(super) fn raw_confirm_runner(succeed: bool) -> impl Fn(&str, &[&str]) -> io::Result<Output> {
    move |prog, args| {
        if prog == "powercfg.exe" && args.first() == Some(&"/getactivescheme") {
            return Ok(out(
                0,
                "Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High)",
            ));
        }
        if succeed {
            Ok(out(0, ""))
        } else {
            Ok(out(1, "simulated failure"))
        }
    }
}

pub(super) fn apply_result(outcome: &str, id: OptimizationId) -> io::Result<()> {
    match outcome {
        "admin-error" if id.requires_admin() => Err(io::Error::other("access denied")),
        "ok" | "admin-error" => Ok(()),
        "error" => Err(io::Error::other("simulated registry error")),
        other => panic!("unknown win_opt confirmation outcome {other}"),
    }
}

fn out(code: i32, stdout: &str) -> Output {
    Output {
        status: exit_status(code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
    }
}

fn exit_status(code: i32) -> ExitStatus {
    #[cfg(windows)]
    {
        use std::os::windows::process::ExitStatusExt;
        ExitStatus::from_raw(u32::try_from(code).unwrap_or(1))
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        ExitStatus::from_raw(code << 8)
    }
}
