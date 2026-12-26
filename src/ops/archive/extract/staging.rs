//! Purpose: Check a staged tree before merging it and record published entries.

use super::rename;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

mod publish;

/// Move what unpacked in `staging` into `destination` after checking clashes.
pub(super) fn settle(staging: &Path, destination: &Path) -> io::Result<()> {
    settle_with(staging, destination, rename::exclusive)
}

pub(super) fn settle_with(
    staging: &Path,
    destination: &Path,
    rename: impl FnMut(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    plain_tree(staging)?;
    check_clashes(staging, destination, Path::new(""))?;
    publish::merge(staging, destination, rename)
}

#[derive(Debug)]
pub(super) struct Partial {
    published: Vec<PathBuf>,
    error: io::Error,
}

impl Partial {
    pub(super) fn published(&self) -> &[PathBuf] {
        &self.published
    }
}

impl fmt::Display for Partial {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "extraction stopped after publishing {} item(s): ",
            self.published.len()
        )?;
        if let Some(failure) = crate::utils::FailedAt::of(&self.error) {
            write!(out, "{}: ", failure.path().display())?;
        }
        self.error.fmt(out)
    }
}

impl std::error::Error for Partial {}

/// Refuse a staged tree holding anything but plain files and folders. The
/// listing already refused links; this is what stands if one got past it,
/// because every later entry could be written through it.
pub(super) fn plain_tree(staging: &Path) -> io::Result<()> {
    plain_below(staging, Path::new(""))
}

#[cfg(unix)]
fn ensure_owner_rwx(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = fs::symlink_metadata(dir) else {
        return;
    };
    let mode = meta.permissions().mode() & 0o7777;
    if meta.is_dir() && mode & 0o700 != 0o700 {
        drop(fs::set_permissions(
            dir,
            fs::Permissions::from_mode(mode | 0o700),
        ));
    }
}

#[expect(
    clippy::filetype_is_file,
    reason = "exactly regular files and folders may be extracted; anything else is refused"
)]
fn plain_below(staging: &Path, relative: &Path) -> io::Result<()> {
    let dir = staging.join(relative);
    #[cfg(unix)]
    ensure_owner_rwx(&dir);
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let relative = relative.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            plain_below(staging, &relative)?;
        } else if !kind.is_file() {
            return Err(io::Error::other(format!(
                "{} is not a plain file or folder; nothing was extracted",
                relative.display()
            )));
        }
    }
    Ok(())
}

/// Refuse the first staged entry the destination already has, unless both
/// are real folders: those are merged, so what is inside them is compared
/// in turn. A link in the destination is never a real folder.
fn check_clashes(staging: &Path, destination: &Path, relative: &Path) -> io::Result<()> {
    for entry in fs::read_dir(staging.join(relative))? {
        let entry = entry?;
        let relative = relative.join(entry.file_name());
        let Some(existing) = existing(&destination.join(&relative))? else {
            continue;
        };
        if !(existing.is_dir() && entry.file_type()?.is_dir()) {
            return Err(clash(&relative, &existing));
        }
        check_clashes(staging, destination, &relative)?;
    }
    Ok(())
}

fn clash(relative: &Path, existing: &fs::Metadata) -> io::Error {
    let why = if existing.is_symlink() {
        "is a link, and extraction never writes through one"
    } else {
        "already exists"
    };
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("{} {why}", relative.display()),
    )
}

/// What is at `path`, the link itself when it is one; `None` when nothing.
fn existing(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests;
