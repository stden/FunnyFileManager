//! Acceptance steps for Windows Performance Bottlenecks diagnostics (`WinBottlenecks`).

use std::io;

use cucumber::{given, then, when};

use super::BehaviorWorld;
use crate::models::win_bottlenecks::{
    BottleneckFinding, BottleneckId, BottleneckMode, BottleneckSeverity, Elevation,
};
use crate::models::{Confirm, Overlay};
use crate::ops::win_bottlenecks;

#[derive(Default)]
pub(super) struct Fixture;

const SAMPLE_ITEMS: &[(BottleneckId, BottleneckSeverity, &str)] = &[
    (
        BottleneckId::PowerThrottling,
        BottleneckSeverity::Critical,
        "Balanced plan",
    ),
    (
        BottleneckId::LowDiskAndTemp,
        BottleneckSeverity::Warning,
        "3.2 GB in %TEMP%",
    ),
    (
        BottleneckId::MemoryPressure,
        BottleneckSeverity::Warning,
        "92% RAM in use",
    ),
    (
        BottleneckId::CpuContention,
        BottleneckSeverity::Healthy,
        "CPU idle 88%",
    ),
    (
        BottleneckId::StartupBloat,
        BottleneckSeverity::Healthy,
        "4 startup entries",
    ),
    (
        BottleneckId::NtfsLastAccess,
        BottleneckSeverity::Critical,
        "NTFS last-access",
    ),
    (
        BottleneckId::SysMainDiskIo,
        BottleneckSeverity::Unknown,
        "SysMain unknown",
    ),
];

fn sample_findings() -> Vec<BottleneckFinding> {
    SAMPLE_ITEMS
        .iter()
        .copied()
        .map(|(id, sev, detail)| finding(id, sev, detail))
        .collect()
}

fn healthy_findings() -> Vec<BottleneckFinding> {
    BottleneckId::ALL
        .iter()
        .map(|&id| finding(id, BottleneckSeverity::Healthy, "Clean after remediation"))
        .collect()
}

fn finding(id: BottleneckId, severity: BottleneckSeverity, detail: &str) -> BottleneckFinding {
    BottleneckFinding {
        id,
        severity,
        detail: detail.to_owned(),
        checked: false,
    }
}

#[given(expr = "a Windows bottlenecks fixture in {word} mode")]
fn open_fixture(world: &mut BehaviorWorld, mode: String) {
    let elevation = match mode.as_str() {
        "admin" => Elevation::Administrator,
        "standard" => Elevation::Standard,
        other => panic!("unknown bottleneck elevation mode {other}"),
    };
    let case = world.case();
    win_bottlenecks::open_with(&mut case.app, sample_findings(), elevation);
    case.paint();
    world.win_bottlenecks = Some(Fixture);
}

#[when("the Windows bottlenecks fixture rescans to healthy findings")]
fn rescan_fixture(world: &mut BehaviorWorld) {
    let case = world.case();
    win_bottlenecks::rescan_with(&mut case.app, healthy_findings);
    case.paint();
}

#[when(expr = "the Windows bottlenecks confirmation fixes with {word} outcome")]
fn confirm_fix_fixture(world: &mut BehaviorWorld, outcome: String) {
    let case = world.case();
    win_bottlenecks::confirm_fix_with(
        &mut case.app,
        |id| fix_result(&outcome, id),
        healthy_findings,
    );
    case.paint();
}

fn fix_result(outcome: &str, id: BottleneckId) -> io::Result<()> {
    match outcome {
        "partial-admin-error" if id.requires_admin() => Err(io::Error::other("elevation required")),
        "ok" | "partial-admin-error" => Ok(()),
        other => panic!("unknown bottleneck outcome {other}"),
    }
}

#[then(expr = "the Windows bottlenecks list has {int} checked items")]
fn checked_count(world: &mut BehaviorWorld, expected: usize) {
    let Overlay::WinBottlenecks(dialog) = &world.case().app.overlay else {
        panic!("expected WinBottlenecks overlay");
    };
    assert_eq!(dialog.checked_ids().len(), expected);
}

#[then(expr = "the Windows bottlenecks confirmation is at {word} answer")]
fn confirm_answer(world: &mut BehaviorWorld, expected_answer: String) {
    let Overlay::WinBottlenecks(dialog) = &world.case().app.overlay else {
        panic!("expected WinBottlenecks overlay");
    };
    let BottleneckMode::Confirm { answer } = dialog.mode else {
        panic!("expected WinBottlenecks Confirm mode");
    };
    let wanted = match expected_answer.as_str() {
        "Yes" => Confirm::Yes,
        "No" => Confirm::No,
        other => panic!("unknown confirm answer {other}"),
    };
    assert_eq!(answer, wanted);
}
