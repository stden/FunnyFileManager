//! Archive creation and extraction status outcomes.

use std::fmt;
use std::path::PathBuf;

use super::display::archive_noun;
use super::{PathMessage, Status};
use crate::path_display::label;

/// Status outcomes for archive packing and unpacking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveStatus {
    Extracted {
        count: usize,
        destination: PathBuf,
    },
    ExtractedWithErrors {
        done: usize,
        total: usize,
        first_error: String,
    },
    Added {
        count: usize,
        archive: PathBuf,
        kept: usize,
    },
}

impl From<ArchiveStatus> for Status {
    fn from(value: ArchiveStatus) -> Self {
        Self::Archive(value)
    }
}

impl ArchiveStatus {
    pub(super) fn path_message(&self) -> Option<PathMessage<'_>> {
        match self {
            Self::Extracted { count, destination } => Some(PathMessage::quoting(
                format!("Extracted {count} {} to ", archive_noun(*count)),
                label(destination),
                "",
            )),
            Self::Added {
                count,
                archive,
                kept,
            } => {
                let leftovers = if *kept > 0 {
                    format!("; {kept} could not be deleted")
                } else {
                    String::new()
                };
                Some(PathMessage::quoting(
                    format!("Added {count} item(s) to "),
                    label(archive),
                    leftovers,
                ))
            }
            Self::ExtractedWithErrors { .. } => None,
        }
    }
}

impl fmt::Display for ArchiveStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(msg) = self.path_message() {
            return write!(f, "{msg}");
        }
        match self {
            Self::ExtractedWithErrors {
                done,
                total,
                first_error,
            } => write!(
                f,
                "Extracted {done} of {total} {}, first error: {first_error}",
                archive_noun(*total)
            ),
            Self::Extracted { .. } | Self::Added { .. } => Ok(()),
        }
    }
}
