//! Secure wipe (`Alt+Del`) status outcomes.

use std::fmt;

use super::{FailedEntry, Status};

/// Status outcomes from wiping selected files or folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WipeStatus {
    Wiped {
        count: usize,
    },
    SharedFiles {
        count: usize,
        shared: usize,
    },
    WithErrors {
        count: usize,
        error_count: usize,
        first_error: FailedEntry,
    },
}

impl From<WipeStatus> for Status {
    fn from(value: WipeStatus) -> Self {
        Self::Wipe(value)
    }
}

impl fmt::Display for WipeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wiped { count } => write!(f, "Wiped {count} item(s)"),
            Self::SharedFiles { count, shared } => write!(
                f,
                "Wiped {count} item(s); {shared} hard-linked file(s) only unlinked, \
                 their data stays under the other names"
            ),
            Self::WithErrors { .. } => Status::from(self.clone())
                .path_message()
                .ok_or(fmt::Error)?
                .fmt(f),
        }
    }
}
