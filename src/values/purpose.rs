//! Whether a file transfer copies or moves/renames entries.

/// Whether the transfer keeps the original.
///
/// One dialog serves both keys: F5 and F6 differ in their title, their button
/// and which controls apply, and in nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Purpose {
    #[default]
    Copy,
    /// F6. Far titles it "Rename/Move".
    Move,
}

impl Purpose {
    /// The dialog's title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Move => "Rename/Move",
        }
    }

    /// The label on the button that does it, with Far's hotkey marker.
    #[must_use]
    pub const fn verb(self) -> &'static str {
        match self {
            Self::Copy => "&Copy",
            Self::Move => "&Rename",
        }
    }

    /// What the status line says was done: `Copied to …`, `Moved 3 item(s)`.
    #[must_use]
    pub const fn done(self) -> &'static str {
        match self {
            Self::Copy => "Copied",
            Self::Move => "Moved",
        }
    }

    /// How the dialog's first line begins.
    #[must_use]
    pub const fn question(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Move => "Rename or move",
        }
    }
}
