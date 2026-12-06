//! Drive and profile picker (`Alt+F1` / `Alt+F2`) status outcomes.

use std::fmt;
use std::path::PathBuf;

use super::{PathMessage, Status};
use crate::path_display::label;

/// Status outcomes from selecting a drive or remote profile in the drive menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveStatus {
    OpenFailed { error: String },
    ChangedTo(PathBuf),
    S3ProfileSelected(String),
}

impl From<DriveStatus> for Status {
    fn from(value: DriveStatus) -> Self {
        Self::Drive(value)
    }
}

impl DriveStatus {
    pub(super) fn path_message(&self) -> Option<PathMessage<'_>> {
        match self {
            Self::ChangedTo(path) => Some(PathMessage::quoting("Changed to ", label(path), "")),
            Self::OpenFailed { .. } | Self::S3ProfileSelected(_) => None,
        }
    }
}

impl fmt::Display for DriveStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(msg) = self.path_message() {
            return write!(f, "{msg}");
        }
        match self {
            Self::OpenFailed { error } => write!(f, "Failed to open drive: {error}"),
            Self::S3ProfileSelected(profile) => write!(f, "S3 profile '{profile}' — connecting"),
            Self::ChangedTo(_) => Ok(()),
        }
    }
}
