//! Purpose: Typed measurements, system switches, and diagnoses for Windows bottleneck probes.

use crate::models::win_bottlenecks::BottleneckSeverity;
#[cfg(windows)]
use crate::models::win_bottlenecks::{BottleneckFinding, BottleneckId};
use crate::ops::windows_tools::find_guid;
use crate::values::entry::FileSize;

pub(super) const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub(super) const ULTIMATE_PERF_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
pub(super) const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub(super) const POWER_SAVER_GUID: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";

/// Outcome of evaluating a single Windows performance bottleneck check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Diagnosis {
    pub severity: BottleneckSeverity,
    pub detail: String,
}

impl Diagnosis {
    #[must_use]
    pub(super) fn new(severity: BottleneckSeverity, detail: impl Into<String>) -> Self {
        Self {
            severity,
            detail: detail.into(),
        }
    }

    #[cfg(windows)]
    #[must_use]
    pub(super) fn into_finding(self, id: BottleneckId) -> BottleneckFinding {
        BottleneckFinding {
            id,
            severity: self.severity,
            detail: self.detail,
            checked: false,
        }
    }
}

/// System drive free and total capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DiskCapacity {
    pub free: FileSize,
    pub total: FileSize,
}

/// Physical RAM currently in use alongside total installed memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct MemoryUsage {
    pub used: FileSize,
    pub total: FileSize,
}

/// Maximum AC processor state percentage parsed from `powercfg /query`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ThrottleCap(u32);

impl ThrottleCap {
    #[must_use]
    pub(super) const fn new(percent: u32) -> Self {
        Self(percent)
    }

    #[must_use]
    pub(super) const fn is_full(self) -> bool {
        self.0 == 100
    }
}

/// Recognized Windows active power plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PowerScheme<'a> {
    PowerSaver,
    Balanced,
    HighOrUltimate,
    Custom(&'a str),
}

impl<'a> PowerScheme<'a> {
    #[must_use]
    pub(super) fn parse(output: &'a str) -> Option<Self> {
        let guid = find_guid(output)?;
        if guid.eq_ignore_ascii_case(POWER_SAVER_GUID) {
            Some(Self::PowerSaver)
        } else if guid.eq_ignore_ascii_case(BALANCED_GUID) {
            Some(Self::Balanced)
        } else if guid.eq_ignore_ascii_case(HIGH_PERF_GUID)
            || guid.eq_ignore_ascii_case(ULTIMATE_PERF_GUID)
        {
            Some(Self::HighOrUltimate)
        } else {
            Some(Self::Custom(guid))
        }
    }
}

/// Whether Windows background app execution is globally disabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BackgroundApps {
    Enabled,
    Disabled,
}

/// Whether Windows Game Mode foreground prioritization is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GameMode {
    On,
    Off,
}

/// Explorer `StartupDelayInMSec` setting state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StartupDelay {
    Default,
    Disabled,
}

/// Parsed status of the Windows `SysMain` service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SysMainState {
    Running,
    Stopped,
    StopPending,
    Unknown,
}

impl SysMainState {
    #[must_use]
    pub(super) fn parse(stdout: &str) -> Self {
        let upper = stdout.to_ascii_uppercase();
        if upper.contains("STOP_PENDING") {
            Self::StopPending
        } else if upper.contains("RUNNING") {
            Self::Running
        } else if upper.contains("STOPPED") {
            Self::Stopped
        } else {
            Self::Unknown
        }
    }
}
