//! Purpose: Trim the file manager's own logs, keeping the newest tail.
//!
//! `ffm_actions.log` and `ffm_errors.log` live in the temporary directory and
//! grow for as long as the process appends to them. Trimming rewrites each
//! file in place so a later append still reaches the same file.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Newest bytes kept in one log. Anything older, up to a line boundary, is
/// what trimming frees.
const TAIL_BYTES: u64 = 64 * 1024;

pub(super) const ACTION_LOG: &str = "ffm_actions.log";
pub(super) const ERROR_LOG: &str = "ffm_errors.log";

const LOGS: [&str; 2] = [ACTION_LOG, ERROR_LOG];

/// Bytes trimming would free under `directory`, or `None` when there is nothing
/// to free.
pub fn reclaimable(directory: &Path) -> io::Result<Option<u64>> {
    let bytes = excess_in(directory)?;
    Ok((bytes > 0).then_some(bytes))
}

/// Trim both logs under `directory`. Returns the bytes removed.
pub fn compact_logs(directory: &Path) -> io::Result<u64> {
    if let Some(result) = super::queue::compact_owned(directory) {
        return result;
    }
    shrink_directory(directory)
}

/// Trim both logs. Used by the log writer so it can drop its handles first.
pub(super) fn shrink_directory(directory: &Path) -> io::Result<u64> {
    let mut freed = 0;
    for name in LOGS {
        freed += shrink_file(&directory.join(name))?;
    }
    Ok(freed)
}

fn excess_in(directory: &Path) -> io::Result<u64> {
    let mut excess = 0;
    for name in LOGS {
        excess += excess_of(&directory.join(name))?;
    }
    Ok(excess)
}

fn excess_of(path: &Path) -> io::Result<u64> {
    let Some(meta) = metadata(path)? else {
        return Ok(0);
    };
    if !shrinkable(&meta) || meta.len() <= TAIL_BYTES {
        return Ok(0);
    }
    Ok(meta.len() - as_u64(read_tail(path, meta.len())?.len())?)
}

fn shrink_file(path: &Path) -> io::Result<u64> {
    let Some(meta) = metadata(path)? else {
        return Ok(0);
    };
    let len = meta.len();
    if !shrinkable(&meta) || len <= TAIL_BYTES {
        return Ok(0);
    }
    let tail = read_tail(path, len)?;
    let kept = as_u64(tail.len())?;
    write_tail(path, len, &tail)?;
    Ok(len - kept)
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[expect(
    clippy::filetype_is_file,
    reason = "a log is a regular file; a pipe or device with its name is not trimmed"
)]
fn shrinkable(meta: &fs::Metadata) -> bool {
    meta.file_type().is_file() && crate::directory::link_count(meta) == 1 && owned(meta)
}

#[cfg(unix)]
fn owned(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.uid() == crate::platform::effective_uid()
}

#[cfg(not(unix))]
const fn owned(_meta: &fs::Metadata) -> bool {
    true
}

fn read_tail(path: &Path, len: u64) -> io::Result<Vec<u8>> {
    let mut file = open_read(path)?;
    file.seek(SeekFrom::Start(len - TAIL_BYTES))?;
    let mut tail = vec![0_u8; usize::try_from(TAIL_BYTES).map_err(io::Error::other)?];
    file.read_exact(&mut tail)?;
    Ok(align(tail))
}

/// Drop the partial line at the start of the window. A window with no newline
/// is one long line, and it stays whole.
fn align(mut tail: Vec<u8>) -> Vec<u8> {
    let Some(index) = tail.iter().position(|byte| *byte == b'\n') else {
        return tail;
    };
    tail.drain(..=index);
    tail
}

fn write_tail(path: &Path, len: u64, tail: &[u8]) -> io::Result<()> {
    let (mut file, meta) = open_write(path)?;
    if !shrinkable(&meta) || meta.len() != len {
        return Err(io::Error::other("Log changed before it could be trimmed"));
    }
    file.seek(SeekFrom::Start(0))?;
    file.write_all(tail)?;
    file.set_len(as_u64(tail.len())?)?;
    file.flush()?;
    Ok(())
}

fn as_u64(len: usize) -> io::Result<u64> {
    u64::try_from(len).map_err(io::Error::other)
}

fn open_read(path: &Path) -> io::Result<fs::File> {
    open_no_follow(path, false).map(|(file, _)| file)
}

fn open_write(path: &Path) -> io::Result<(fs::File, fs::Metadata)> {
    open_no_follow(path, true)
}

fn open_no_follow(path: &Path, write: bool) -> io::Result<(fs::File, fs::Metadata)> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = OpenOptions::new();
        options.read(true).write(write);
        let file = options
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Ok((file, meta))
    }
    #[cfg(not(unix))]
    {
        let mut options = OpenOptions::new();
        options.read(true).write(write);
        crate::fileload::open_regular_with_metadata(path, &options)
    }
}

#[cfg(test)]
mod tests;
