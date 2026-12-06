//! Folder bookmark status outcomes.

use std::fmt;
use std::path::PathBuf;

use super::{PathMessage, Status};
use crate::models::BookmarkSlot;
use crate::path_display::label;

/// Status outcomes for setting, jumping to, or clearing folder bookmarks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookmarkStatus {
    Set { slot: BookmarkSlot, path: PathBuf },
    Opened { slot: BookmarkSlot, path: PathBuf },
    OpenFailed { slot: BookmarkSlot, error: String },
    Empty { slot: BookmarkSlot },
    InvalidSlot { slot: String },
}

impl From<BookmarkStatus> for Status {
    fn from(value: BookmarkStatus) -> Self {
        Self::Bookmark(value)
    }
}

impl BookmarkStatus {
    pub(super) fn path_message(&self) -> Option<PathMessage<'_>> {
        match self {
            Self::Set { slot, path } => Some(PathMessage::quoting(
                format!("Bookmark {slot} set to "),
                label(path),
                "",
            )),
            Self::Opened { slot, path } => Some(PathMessage::quoting(
                format!("Opened bookmark {slot}: "),
                label(path),
                "",
            )),
            Self::OpenFailed { .. } | Self::Empty { .. } | Self::InvalidSlot { .. } => None,
        }
    }
}

impl fmt::Display for BookmarkStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(msg) = self.path_message() {
            return write!(f, "{msg}");
        }
        match self {
            Self::OpenFailed { slot, error } => {
                write!(f, "Failed to open bookmark {slot}: {error}")
            }
            Self::Empty { slot } => write!(f, "Bookmark {slot} is empty"),
            Self::InvalidSlot { slot } => write!(f, "Invalid bookmark slot {slot}"),
            Self::Set { .. } | Self::Opened { .. } => Ok(()),
        }
    }
}
