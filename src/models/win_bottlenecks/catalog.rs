//! Purpose: Catalog of Windows performance bottlenecks that `FunnyFileManager` can detect and fix.

/// Supported Windows performance bottleneck diagnostics and remediations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottleneckId {
    PowerThrottling,
    LowDiskAndTemp,
    MemoryPressure,
    CpuContention,
    StartupBloat,
    NtfsLastAccess,
    SysMainDiskIo,
}

impl BottleneckId {
    /// Ordered list of bottleneck checks shown in the diagnostic panel.
    pub const ALL: [Self; 7] = [
        Self::PowerThrottling,
        Self::LowDiskAndTemp,
        Self::MemoryPressure,
        Self::CpuContention,
        Self::StartupBloat,
        Self::NtfsLastAccess,
        Self::SysMainDiskIo,
    ];

    /// User-facing title shown in the checklist and confirmation dialog.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::PowerThrottling => "Power plan and CPU throttling",
            Self::LowDiskAndTemp => "System drive and %TEMP% bloat",
            Self::MemoryPressure => "Memory pressure and background apps",
            Self::CpuContention => "CPU load and foreground priority",
            Self::StartupBloat => "Startup apps and login delay",
            Self::NtfsLastAccess => "NTFS last-access disk overhead",
            Self::SysMainDiskIo => "SysMain (Superfetch) disk I/O",
        }
    }

    /// Whether applying the automated fix requires Administrator privileges.
    #[must_use]
    pub const fn requires_admin(self) -> bool {
        matches!(self, Self::NtfsLastAccess | Self::SysMainDiskIo)
    }
}

/// Severity of a probed Windows performance bottleneck.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BottleneckSeverity {
    Critical,
    Warning,
    Healthy,
    #[default]
    Unknown,
}

impl BottleneckSeverity {
    /// Short severity badge displayed beside each diagnostic row.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::Warning => "WARNING",
            Self::Healthy => "OK",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// Whether this finding represents an active bottleneck that should be fixed.
    #[must_use]
    pub const fn is_issue(self) -> bool {
        matches!(self, Self::Critical | Self::Warning)
    }
}

/// Direction to step keyboard focus across bottleneck rows and action buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusDirection {
    Forward,
    Backward,
}

/// Windows process privilege level for bottleneck diagnostics and fixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevation {
    Standard,
    Administrator,
}

impl Elevation {
    /// Converts a platform elevation check into a typed privilege state.
    #[must_use]
    pub const fn from_elevated(elevated: bool) -> Self {
        if elevated {
            Self::Administrator
        } else {
            Self::Standard
        }
    }

    /// Whether the current session has Administrator rights.
    #[must_use]
    pub const fn is_admin(self) -> bool {
        matches!(self, Self::Administrator)
    }
}

/// A pending diagnostic request. Only an explicitly confirmed fix may apply changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottleneckWork {
    Scan,
    Rescan,
    Apply,
}

impl BottleneckWork {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Scan | Self::Rescan => "Scanning Windows performance...",
            Self::Apply => "Applying selected fixes and refreshing results...",
        }
    }
}
