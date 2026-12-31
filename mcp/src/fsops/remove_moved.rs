//! Purpose: Finish a move across filesystems — remove from the source only
//! what the copy holds, and say what stayed behind.

use super::Moved;
use std::fmt;
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// A move across filesystems whose copy landed whole, but part of whose
/// source stayed where it was: `path` could not be removed, for `reason`.
///
/// Reported beside the copy, never instead of it. The old report was the
/// removal's error alone: a caller who believed the move had failed deleted
/// the "extra" copy, which by then held the only copy of what the removal
/// had already taken.
#[derive(Debug)]
pub struct LeftBehind {
    /// The first thing the source kept.
    pub path: PathBuf,
    pub reason: io::Error,
}

impl fmt::Display for LeftBehind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the copy is complete, but this stayed in the source: {}: {}",
            self.path.display(),
            self.reason
        )
    }
}

/// Remove `source` now that `copy` holds all of it — only what the copy
/// holds, deepest first, and never anything else.
///
/// An entry the copy lacks appeared after it was made, and stays; so does one
/// that no longer matches its copy, and anything that will not go. The walk
/// carries on past them, because everything else is safely in the copy, and
/// reports the first as [`LeftBehind`]. Links are removed, never followed.
pub fn remove_moved(source: &Path, copy: &Path) -> Moved {
    let mut first = None;
    remove_held(source, copy, &mut first);
    first.map_or(Moved::Whole, Moved::Leaving)
}

type Kept = Option<LeftBehind>;

fn remove_held(source: &Path, copy: &Path, first: &mut Kept) {
    // `symlink_metadata`, not `exists()`: a dangling link in the copy is a
    // copy of a dangling link, and its source goes too.
    if fs::symlink_metadata(copy).is_err() {
        let reason = io::Error::other("it appeared after the copy was made");
        return keep(first, source, reason);
    }
    if let Err(reason) = holds(copy, source) {
        return keep(first, source, reason);
    }
    // A link is never a folder here, so it is never walked into.
    if fs::symlink_metadata(source).is_ok_and(|meta| meta.is_dir()) {
        remove_contents(source, copy, first);
    }
    // A file or a link is unlinked; a folder goes once it is empty — and it
    // is not, if something inside it stayed.
    #[cfg(test)]
    if let Err(reason) = forced_refusal(source) {
        return keep(first, source, reason);
    }
    if let Err(reason) = super::remove_entry(source, false) {
        keep(first, source, reason);
    }
}

/// Whether `copy` still holds what `source` holds: the same kind of entry,
/// the same link target, the same bytes. Folders are compared entry by entry
/// by the walk itself.
fn holds(copy: &Path, source: &Path) -> io::Result<()> {
    let kind = fs::symlink_metadata(source)?.file_type();
    let same = if kind.is_dir() {
        fs::symlink_metadata(copy)?.is_dir()
    } else if kind.is_symlink() {
        fs::read_link(source)? == fs::read_link(copy)?
    } else {
        // Opened only when regular: a FIFO would block and a device never end.
        regular(source)? && regular(copy)? && same_bytes(source, copy)?
    };
    if same {
        Ok(())
    } else {
        Err(io::Error::other("it changed after the copy was made"))
    }
}

#[expect(
    clippy::filetype_is_file,
    reason = "only regular files are compared: a FIFO would block"
)]
fn regular(path: &Path) -> io::Result<bool> {
    Ok(fs::symlink_metadata(path)?.file_type().is_file())
}

fn same_bytes(source: &Path, copy: &Path) -> io::Result<bool> {
    let (source, copy) = (fs::File::open(source)?, fs::File::open(copy)?);
    if source.metadata()?.len() != copy.metadata()?.len() {
        return Ok(false);
    }
    let mut source = io::BufReader::with_capacity(64 * 1024, source);
    let mut copy = io::BufReader::with_capacity(64 * 1024, copy);
    loop {
        let (left, right) = (source.fill_buf()?, copy.fill_buf()?);
        let step = left.len().min(right.len());
        if step == 0 {
            return Ok(left.len() == right.len());
        }
        if left.get(..step) != right.get(..step) {
            return Ok(false);
        }
        source.consume(step);
        copy.consume(step);
    }
}

fn remove_contents(folder: &Path, copy: &Path, first: &mut Kept) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(reason) => return keep(first, folder, reason),
    };
    remove_entries(folder, copy, entries, first);
}

/// Continue after enumeration failures, preserving the first source entry that stayed.
fn remove_entries(
    folder: &Path,
    copy: &Path,
    entries: impl IntoIterator<Item = io::Result<fs::DirEntry>>,
    first: &mut Kept,
) {
    for entry in entries {
        match entry {
            Ok(entry) => remove_held(&entry.path(), &copy.join(entry.file_name()), first),
            Err(reason) => keep(first, folder, reason),
        }
    }
}

/// Remember the first thing that stayed; a folder that stayed only because
/// of it is not news.
fn keep(first: &mut Kept, path: &Path, reason: io::Error) {
    first.get_or_insert_with(|| LeftBehind {
        path: path.to_path_buf(),
        reason,
    });
}

// Refuses to remove an entry of this name, as the kernel refuses a user an
// entry of a folder they may not write to — which root never is.
// Thread-local: the move runs on the calling thread.
#[cfg(test)]
thread_local! {
    pub static FORCE_REMOVAL_REFUSAL: std::cell::Cell<Option<&'static str>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn forced_refusal(path: &Path) -> io::Result<()> {
    let refused = FORCE_REMOVAL_REFUSAL.get();
    if refused.is_some_and(|name| path.file_name() == Some(std::ffi::OsStr::new(name))) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "forced removal refusal",
        ));
    }
    Ok(())
}
