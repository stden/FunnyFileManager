//! Purpose: Count allocated space per child, in one cancellable pass over one filesystem.
//! A descriptor per level keeps lookups relative to the parent we actually opened.
//! The first entry encountered gets the blocks of a shared inode, as in du.

use super::{Measured, Shape};
use rustix::fs::{open, openat, statat, AtFlags, Dir, FileType, Mode, OFlags, Stat};
use std::collections::HashSet;
use std::ffi::CStr;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

fn flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW
}

fn child(parent: &Dir, name: &CStr, expected: &Stat) -> io::Result<Dir> {
    let dir = Dir::new(openat(parent.fd()?, name, flags(), Mode::empty())?)?;
    let opened = dir.stat()?;
    if opened.st_dev != expected.st_dev || opened.st_ino != expected.st_ino {
        return Err(io::Error::other("Directory changed while scanning"));
    }
    Ok(dir)
}

fn shape(stat: &Stat) -> Shape {
    match FileType::from_raw_mode(stat.st_mode) {
        FileType::RegularFile => Shape::File,
        FileType::Symlink => Shape::Link,
        FileType::Directory => Shape::Folder,
        _ => Shape::Special,
    }
}

/// Update the top-level row whose subtree is currently being visited.
fn record(rows: &mut Vec<Measured>, name: &CStr, stat: &Stat, kind: Shape, direct: bool) {
    if direct {
        rows.push(Measured {
            name: name.to_string_lossy().into_owned(),
            shape: kind,
            bytes: 0,
            git_entries: 0,
            unread: 0,
        });
    }
    if let Some(row) = rows.last_mut() {
        let blocks = u64::try_from(stat.st_blocks).unwrap_or_default();
        row.bytes = row.bytes.saturating_add(blocks.saturating_mul(512));
        if !direct && name.to_bytes() == b".git" {
            row.git_entries += 1;
        }
    }
}

fn visit(
    stack: &mut Vec<Dir>,
    rows: &mut Vec<Measured>,
    include: &mut impl FnMut(&Stat, Shape) -> bool,
) -> io::Result<()> {
    let direct = stack.len() == 1;
    let Some(parent) = stack.last_mut() else {
        return Ok(());
    };
    let Some(entry) = parent.read() else {
        stack.pop();
        return Ok(());
    };
    let entry = match entry {
        Ok(entry) => entry,
        Err(err) => {
            stack.pop();
            return Err(err.into());
        }
    };
    let name = entry.file_name();
    if matches!(name.to_bytes(), b"." | b"..") {
        return Ok(());
    }
    let stat = statat(parent.fd()?, name, AtFlags::SYMLINK_NOFOLLOW)?;
    let kind = shape(&stat);
    if include(&stat, kind) {
        record(rows, name, &stat, kind, direct);
        if kind == Shape::Folder {
            let dir = child(parent, name, &stat)?;
            stack.push(dir);
        }
    }
    Ok(())
}

/// No entry or time budget here: this walk only runs on a worker.
pub fn measure(root: &Path, cancel: &AtomicBool) -> io::Result<(Vec<Measured>, usize)> {
    let dir = Dir::new(open(root, flags() & !OFlags::NOFOLLOW, Mode::empty())?)?;
    let root_stat = dir.stat()?;
    let mut seen = HashSet::from([root_stat.st_ino]);
    walk(dir, cancel, |stat, kind| {
        stat.st_dev == root_stat.st_dev
            && ((kind != Shape::Folder && stat.st_nlink == 1) || seen.insert(stat.st_ino))
    })
}

fn walk(
    dir: Dir,
    cancel: &AtomicBool,
    mut include: impl FnMut(&Stat, Shape) -> bool,
) -> io::Result<(Vec<Measured>, usize)> {
    let mut stack = vec![dir];
    let mut rows = Vec::new();
    let mut unread = 0;
    while !stack.is_empty() {
        if cancel.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if visit(&mut stack, &mut rows, &mut include).is_err() {
            unread += 1;
        }
    }
    Ok((rows, unread))
}

#[cfg(test)]
mod tests;
