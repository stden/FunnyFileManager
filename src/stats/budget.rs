//! Purpose: How much one measurement may spend — the entries it may visit and
//! the wall-clock time it may take — and which of the two ran out first.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
#[cfg(unix)]
use std::{collections::HashSet, fs};

/// The limit a measurement ran into. Named, so the message can say which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Entries,
    Time,
    Cancelled,
}

/// What one measurement may spend, shared by every walk inside it.
#[derive(Debug, Clone)]
pub struct Budget {
    entries: usize,
    deadline: Option<Instant>,
    cancel: Option<Arc<AtomicBool>>,
    stop: Option<Stop>,
    /// Files with several names already sized in this measurement.
    #[cfg(unix)]
    linked: HashSet<(u64, u64)>,
}

impl Budget {
    /// A budget of `entries`, and of `time` as well when one is given.
    #[must_use]
    pub fn new(entries: usize, time: Option<Duration>) -> Self {
        Self {
            entries,
            deadline: time.map(|time| Instant::now() + time),
            cancel: None,
            stop: None,
            #[cfg(unix)]
            linked: HashSet::new(),
        }
    }

    /// A budget that also stops promptly when `cancel` becomes `true`.
    #[must_use]
    pub fn with_cancel(entries: usize, time: Option<Duration>, cancel: Arc<AtomicBool>) -> Self {
        Self {
            entries,
            deadline: time.map(|time| Instant::now() + time),
            cancel: Some(cancel),
            stop: None,
            #[cfg(unix)]
            linked: HashSet::new(),
        }
    }

    /// The limit that ran out, if one did.
    #[must_use]
    pub const fn stop(&self) -> Option<Stop> {
        self.stop
    }

    /// Whether the file's size is still to be counted: a file with several
    /// names takes its space once, under the first one met, as in `du`.
    #[cfg(unix)]
    pub(super) fn first_name_of(&mut self, file: &fs::Metadata) -> bool {
        use std::os::unix::fs::MetadataExt;
        !file.is_file() || file.nlink() < 2 || self.linked.insert((file.dev(), file.ino()))
    }

    /// Spend one entry. `false` once the budget is gone, and it stays gone.
    pub(super) fn spend(&mut self) -> bool {
        if self.stop.is_some() {
            return false;
        }
        if self
            .cancel
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            self.stop = Some(Stop::Cancelled);
            return false;
        }
        if self.entries == 0 {
            self.stop = Some(Stop::Entries);
            return false;
        }
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.stop = Some(Stop::Time);
            return false;
        }
        self.entries -= 1;
        true
    }
}
