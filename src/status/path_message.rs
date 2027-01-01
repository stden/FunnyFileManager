//! Purpose: `PathMessage` — a status message split around the path it quotes — and `Status::path_message`, which asks each outcome family for one.

use super::Status;
pub use crate::values::path_message::PathMessage;

mod operations;
mod places;

impl Status {
    /// This outcome's message split around the path it quotes, or `None` for
    /// one that never quotes a path (every outcome the families below leave
    /// out). An outcome that quotes one only sometimes — a copy of several
    /// entries counts them — has an empty `path` then. The one place these
    /// messages are worded: `Display` prints exactly these parts.
    #[must_use]
    pub fn path_message(&self) -> Option<PathMessage<'_>> {
        self.view_path_message()
            .or_else(|| self.edit_path_message())
            .or_else(|| self.file_path_message())
            .or_else(|| self.archive_path_message())
            .or_else(|| self.run_path_message())
            .or_else(|| self.failure_path_message())
            .or_else(|| self.attributes_path_message())
    }
}
