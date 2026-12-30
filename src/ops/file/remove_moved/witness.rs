//! Purpose: the test seam a finished move reports its moments to: what was made
//! durable, and when the source began to go.

#[cfg(any(test, tarpaulin))]
use std::path::{Path, PathBuf};

/// A moment of finishing a move.
#[cfg(any(test, tarpaulin))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    /// A file or folder of the copy was flushed to its filesystem.
    #[cfg(unix)]
    Synced(PathBuf),
    /// A file or folder of the source is about to be removed.
    Removing(PathBuf),
}

#[cfg(any(test, tarpaulin))]
thread_local! {
    /// Moments of the moves run on this thread, while a test is collecting.
    pub static MOMENTS: std::cell::RefCell<Option<Vec<Moment>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(any(test, tarpaulin))]
pub(super) fn removing(path: &Path) {
    record(Moment::Removing(path.to_path_buf()));
}

#[cfg(any(test, tarpaulin))]
pub(super) fn record(moment: Moment) {
    MOMENTS.with(|moments| {
        if let Some(seen) = moments.borrow_mut().as_mut() {
            seen.push(moment);
        }
    });
}

// A name whose move is refused its flush, as a failing disk refuses it.
#[cfg(any(test, tarpaulin))]
thread_local! {
    pub static FORCE_SYNC_FAILURE: std::cell::Cell<Option<&'static str>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(any(test, tarpaulin))]
pub(super) fn forced_sync_failure(source: &Path) -> std::io::Result<()> {
    let refused = FORCE_SYNC_FAILURE.get();
    if refused.is_some_and(|name| source.file_name() == Some(std::ffi::OsStr::new(name))) {
        return Err(std::io::Error::other("forced flush failure"));
    }
    Ok(())
}
