//! `KeePass` vault and clipboard secret status outcomes.

use std::fmt;

use super::{Secret, Status};

/// Status outcomes from opening, unlocking, editing, and copying from a vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultStatus {
    Opened(String),
    Locked,
    Remembered,
    Unlocked { entries: usize },
    EntryDeleted,
    ChangeUndone,
    UnlockFailed,
    Copied(Secret),
    CopiedViaOsc52(Secret),
    CopyFailed { error: String },
}

impl From<VaultStatus> for Status {
    fn from(value: VaultStatus) -> Self {
        Self::Vault(value)
    }
}

impl fmt::Display for VaultStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Opened(name) => write!(f, "Opened {name}: enter the master password"),
            Self::Locked => write!(f, "Vault locked"),
            Self::Remembered => write!(
                f,
                "Vault closed; key remembered for this session (5 min idle)"
            ),
            Self::Unlocked { entries } => write!(f, "Vault unlocked: {entries} entries"),
            Self::EntryDeleted => write!(f, "KeePass entry deleted"),
            Self::ChangeUndone => write!(f, "Last KeePass change undone"),
            Self::UnlockFailed => write!(f, "Unlock failed"),
            Self::Copied(secret) => write!(f, "{} copied", secret.label()),
            Self::CopiedViaOsc52(secret) => {
                write!(f, "{} sent to the terminal via OSC 52", secret.label())
            }
            Self::CopyFailed { error } => write!(f, "Copy failed: {error}"),
        }
    }
}
