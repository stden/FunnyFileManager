//! File attributes (`Ctrl+A`) status outcomes.

use std::fmt;

use super::{FailedEntry, Status};

/// Status outcomes for updating attributes and timestamps on selected entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributesStatus {
    Set {
        count: usize,
    },
    WithErrors {
        count: usize,
        error_count: usize,
        first_error: FailedEntry,
    },
}

impl From<AttributesStatus> for Status {
    fn from(value: AttributesStatus) -> Self {
        Self::Attributes(value)
    }
}

impl fmt::Display for AttributesStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Set { count } => write!(f, "Attributes set on {count} object(s)"),
            Self::WithErrors { .. } => Status::from(self.clone())
                .path_message()
                .ok_or(fmt::Error)?
                .fmt(f),
        }
    }
}
