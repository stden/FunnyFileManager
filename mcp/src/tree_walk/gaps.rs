//! Purpose: What a walk could not cover, so that no answer passes for complete.

use serde_json::{json, Value};
use std::io;

/// Why a walk's answer may be partial.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Gaps {
    /// The walk stopped at a budget or result limit with more left to see.
    pub truncated: bool,
    /// Folders, entries or files left out because reading them failed.
    pub skipped: usize,
}

impl Gaps {
    /// Count one thing left out because of an error.
    pub const fn skip(&mut self) {
        self.skipped += 1;
    }

    /// The value, or one more thing left out.
    pub fn read<T>(&mut self, result: io::Result<T>) -> Option<T> {
        result.map_err(|_unreadable| self.skip()).ok()
    }

    /// The readable entries of a folder listing.
    pub fn listed<T>(
        &mut self,
        listing: io::Result<impl Iterator<Item = io::Result<T>>>,
    ) -> Vec<T> {
        let entries = self.read(listing).into_iter().flatten();
        entries.filter_map(|entry| self.read(entry)).collect()
    }

    /// A file that could not be read as text: a binary one is no gap.
    pub fn unread(&mut self, error: &io::Error) {
        if error.kind() != io::ErrorKind::InvalidData {
            self.skip();
        }
    }

    /// Add what another walk could not cover.
    pub const fn merge(&mut self, other: Self) {
        self.truncated |= other.truncated;
        self.skipped += other.skipped;
    }

    /// Whether nothing was left out.
    #[must_use]
    pub const fn complete(self) -> bool {
        !self.truncated && self.skipped == 0
    }

    /// Record both facts in a JSON object answer.
    pub fn report(self, answer: &mut Value) {
        if let Some(object) = answer.as_object_mut() {
            object.insert("truncated".to_owned(), json!(self.truncated));
            object.insert("skipped_errors".to_owned(), json!(self.skipped));
        }
    }
}

#[cfg(test)]
mod tests;
