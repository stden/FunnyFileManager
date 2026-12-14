//! Purpose: Typed catalog of Windows Performance & Power optimizations.

/// Supported Windows Performance & Power optimization items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationId {
    PowerPlan,
    GameMode,
    WindowAnimations,
    VisualEffects,
    TransparencyEffects,
    MenuShowDelay,
    HardwareGpuScheduling,
}

impl OptimizationId {
    /// Ordered list shown in the Windows Optimizations panel.
    pub const ALL: [Self; 7] = [
        Self::PowerPlan,
        Self::GameMode,
        Self::WindowAnimations,
        Self::VisualEffects,
        Self::TransparencyEffects,
        Self::MenuShowDelay,
        Self::HardwareGpuScheduling,
    ];

    /// User-facing label for the checklist row and confirmation summary.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::PowerPlan => "High Performance power plan",
            Self::GameMode => "Enable Windows Game Mode",
            Self::WindowAnimations => "Disable window animations",
            Self::VisualEffects => "Visual Effects: best performance",
            Self::TransparencyEffects => "Disable transparency effects",
            Self::MenuShowDelay => "Reduce menu show delay (50 ms)",
            Self::HardwareGpuScheduling => "Hardware-accelerated GPU scheduling",
        }
    }

    /// Whether this item belongs to the low-risk Safe preset.
    #[must_use]
    pub const fn safe(self) -> bool {
        !matches!(self, Self::PowerPlan | Self::HardwareGpuScheduling)
    }

    /// Whether applying or reverting this item modifies HKLM (needs Admin).
    #[must_use]
    pub const fn requires_admin(self) -> bool {
        matches!(self, Self::HardwareGpuScheduling)
    }
}
