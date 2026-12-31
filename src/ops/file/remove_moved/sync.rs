//! Purpose: make the copy durable before the source goes. A move across
//! filesystems whose source is removed while the copy still sits in the page
//! cache can lose both to a power cut.

#[cfg(unix)]
use rustix::io::Errno;
use std::{io, path::Path};

/// Flush everything in `copy` that stands for something in `source`, then the
/// folder holding `copy`, which has its new name.
///
/// One `fsync` per entry, and one full flush at the end: on macOS only the
/// latter (`F_FULLFSYNC`) empties the drive's own cache, and it is slow enough
/// to ask for once rather than for every file.
#[cfg(unix)]
pub(super) fn sync_copy(source: &Path, copy: &Path) -> io::Result<()> {
    #[cfg(any(test, tarpaulin))]
    super::witness::forced_sync_failure(source)?;
    sync_entries(source, copy)?;
    copy.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map_or(Ok(()), |parent| flush(parent, Flush::Drive))
}

/// Elsewhere a folder cannot be opened to be flushed; left to the system.
#[cfg(not(unix))]
#[cfg_attr(
    not(any(test, tarpaulin)),
    expect(
        clippy::unnecessary_wraps,
        unused_variables,
        reason = "the Unix one flushes and can fail"
    )
)]
pub(super) fn sync_copy(source: &Path, _copy: &Path) -> io::Result<()> {
    #[cfg(any(test, tarpaulin))]
    super::witness::forced_sync_failure(source)?;
    Ok(())
}

/// Folders after their contents. Links and special files have no contents to
/// flush and are never opened; a missing copy keeps its source anyway.
#[cfg(unix)]
fn sync_entries(source: &Path, copy: &Path) -> io::Result<()> {
    let Ok(copied) = std::fs::symlink_metadata(copy) else {
        return Ok(());
    };
    if copied.is_dir() {
        // What cannot be listed cannot be removed either.
        if let Ok(entries) = std::fs::read_dir(source) {
            for entry in entries.flatten() {
                sync_entries(&entry.path(), &copy.join(entry.file_name()))?;
            }
        }
    } else if !copied.is_file() {
        return Ok(());
    }
    flush(copy, Flush::Entry)
}

#[cfg(unix)]
#[derive(Clone, Copy)]
enum Flush {
    /// To the drive.
    Entry,
    /// Through the drive's cache.
    Drive,
}

#[cfg(unix)]
fn flush(path: &Path, how: Flush) -> io::Result<()> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        // A copy its new owner may not read cannot be flushed from here.
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return Ok(()),
        Err(error) => return Err(error),
    };
    flush_with(how, || file.sync_all(), || rustix::fs::fsync(&file))?;
    #[cfg(any(test, tarpaulin))]
    super::witness::record(super::witness::Moment::Synced(path.to_path_buf()));
    Ok(())
}

/// A flush through the drive's cache falls back to a plain one only where the
/// filesystem has none; any other failure is the caller's to hear about.
#[cfg(unix)]
fn flush_with(
    how: Flush,
    full: impl FnOnce() -> io::Result<()>,
    plain: impl FnOnce() -> Result<(), Errno>,
) -> io::Result<()> {
    if matches!(how, Flush::Drive) {
        match full() {
            Err(error) if Errno::from_io_error(&error).is_some_and(has_no_flush) => {}
            outcome => return outcome,
        }
    }
    match plain() {
        Err(error) if !has_no_flush(error) => Err(error.into()),
        _ => Ok(()),
    }
}

/// Filesystems, network ones above all, that answer a flush with "not here".
#[cfg(unix)]
fn has_no_flush(error: Errno) -> bool {
    [Errno::NOTSUP, Errno::OPNOTSUPP, Errno::INVAL, Errno::NOSYS].contains(&error)
}

#[cfg(all(test, unix))]
mod tests;
