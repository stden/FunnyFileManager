//! Purpose: What a batch of copies or moves achieved before the first failure.

use std::{
    io,
    path::{Path, PathBuf},
};

use super::super::{merge::PartialMerge, remove_moved::LeftBehind};
use crate::copy::Purpose;
use crate::status::{FailedEntry, Landed, Status};
use crate::utils::FailedAt;

/// What a batch of copies/moves achieved. The batch stops at the first item
/// that fails, as Far's does, so the user sees what went wrong before
/// anything else is touched; the failure is collected instead of propagated,
/// so what was done before it is still reported.
#[derive(Default)]
pub(in crate::ops::file) struct BatchOutcome {
    pub(in crate::ops::file) count: usize,
    pub(in crate::ops::file) first_dest: Option<PathBuf>,
    pub(in crate::ops::file) errors: Vec<FailedEntry>,
    /// Selected items not started because an earlier one failed.
    pub(in crate::ops::file) left: usize,
    /// Why the first failure happened, when it was a refusal.
    pub(in crate::ops::file) denial: Option<crate::models::Denial>,
    cancellation: Cancellation,
}

#[derive(Default)]
enum Cancellation {
    #[default]
    None,
    Requested,
    PartialFolder,
}

impl BatchOutcome {
    pub(in crate::ops::file) fn start_failed(sources: &[PathBuf], error: io::Error) -> Self {
        let mut outcome = Self {
            left: sources.len().saturating_sub(1),
            ..Self::default()
        };
        let source = sources
            .first()
            .map_or_else(|| Path::new(""), PathBuf::as_path);
        outcome.record(source, Err(error));
        outcome
    }

    pub(in crate::ops::file) fn record(&mut self, source: &Path, result: io::Result<PathBuf>) {
        let error = match result {
            Ok(dest) => return self.landed(dest),
            Err(error) => error,
        };
        if PartialMerge::is_in(&error) {
            self.cancellation = Cancellation::PartialFolder;
            return;
        }
        if crate::progress::is_transfer_cancellation(&error) {
            self.cancellation = Cancellation::Requested;
            return;
        }
        // Which file, and why — kept apart until something decides how to
        // show them. Formatting here threw the two away in one string.
        if let Some(left) = LeftBehind::of(&error) {
            // Moved whole, and part of the source stayed: both are true, and
            // the user acts on each — keep the copy, deal with what stayed.
            self.landed(left.moved_to.clone());
            self.errors.push(FailedEntry::new(&left.path, left));
            return;
        }
        let failed = FailedAt::of(&error).map_or(source, |at| at.path());
        if self.errors.is_empty() {
            self.denial = super::super::denied::classify(failed, &error);
        }
        self.errors.push(FailedEntry::new(failed, &error));
    }

    /// Whether the batch has to stop: an item failed.
    pub(in crate::ops::file) fn stopped(&self) -> bool {
        !self.errors.is_empty() || !matches!(self.cancellation, Cancellation::None)
    }

    pub(in crate::ops::file) fn status(
        &self,
        purpose: Purpose,
        skipped: usize,
        renamed: usize,
    ) -> Status {
        if let Some(first) = self.errors.first() {
            return stopped_status(purpose, self.count, self.errors.len(), first);
        }
        match self.cancellation {
            Cancellation::Requested if self.count > 0 => Status::TransferCancelledAfter {
                purpose,
                count: self.count,
            },
            Cancellation::Requested => Status::TransferCancelled(purpose),
            Cancellation::PartialFolder => Status::TransferCancelledInFolder {
                purpose,
                count: self.count,
            },
            Cancellation::None => Status::Transferred {
                purpose,
                landed: Landed::of(self.count, self.first_dest.clone()),
                skipped,
                renamed,
            },
        }
    }

    fn landed(&mut self, dest: PathBuf) {
        self.first_dest.get_or_insert(dest);
        self.count += 1;
    }
}

/// "Copied N item(s), M error(s): …" or its move twin.
pub(in crate::ops::file) fn stopped_status(
    purpose: Purpose,
    count: usize,
    error_count: usize,
    first_error: &FailedEntry,
) -> Status {
    let first_error = first_error.clone();
    match purpose {
        Purpose::Copy => Status::CopiedWithErrors {
            count,
            error_count,
            first_error,
        },
        Purpose::Move => Status::MovedWithErrors {
            count,
            error_count,
            first_error,
        },
    }
}

#[cfg(test)]
mod tests;
