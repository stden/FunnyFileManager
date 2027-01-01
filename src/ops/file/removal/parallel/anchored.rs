//! Purpose: Every step of a tree removal, taken relative to the open handle of
//! the tree's root. A folder swapped for a link after it was listed is refused
//! here instead of followed (the class of CVE-2022-21658).

use std::ffi::{CStr, OsStr};
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rustix::fs::{openat, statat, unlinkat, AtFlags, Dir, DirEntry, FileType, Mode, OFlags, CWD};

/// A link's kind needs no special removal on Unix.
#[derive(Clone, Copy)]
pub(in crate::ops::file::removal) struct LinkKind;

/// One listed name: whether it is a folder, and how to unlink it.
pub(super) type Listed = (PathBuf, io::Result<(bool, LinkKind)>);

pub(super) struct Tree {
    root: PathBuf,
    handle: OnceLock<OwnedFd>,
}

/// Open the folder `name` in `parent`; a link or anything else is an error.
fn open_folder(parent: impl std::os::fd::AsFd, name: &Path) -> io::Result<OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    Ok(openat(parent, name, flags, Mode::empty())?)
}

/// The kind the listing told, or what the entry itself says when it did not.
pub(super) fn kind_of(folder: &OwnedFd, name: &CStr, listed: FileType) -> io::Result<FileType> {
    if listed != FileType::Unknown {
        return Ok(listed);
    }
    let stat = statat(folder, name, AtFlags::SYMLINK_NOFOLLOW)?;
    Ok(FileType::from_raw_mode(stat.st_mode))
}

/// The entry of `folder` at `dir`, unless it is `.` or `..`.
fn listed(folder: &OwnedFd, dir: &Path, entry: &DirEntry) -> Option<Listed> {
    let name = entry.file_name();
    if matches!(name.to_bytes(), b"." | b"..") {
        return None;
    }
    let kind = kind_of(folder, name, entry.file_type())
        .map(|kind| (kind == FileType::Directory, LinkKind));
    Some((dir.join(OsStr::from_bytes(name.to_bytes())), kind))
}

impl Tree {
    pub(super) fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            handle: OnceLock::new(),
        }
    }

    /// The handle of `dir`, reached from the root one component at a time, so
    /// that no component may be a link. The first call pins the root itself.
    pub(super) fn folder(&self, dir: &Path) -> io::Result<OwnedFd> {
        let root = if let Some(handle) = self.handle.get() {
            handle
        } else {
            let opened = open_folder(CWD, &self.root)?;
            self.handle.get_or_init(|| opened)
        };
        let below = dir.strip_prefix(&self.root).map_err(io::Error::other)?;
        below
            .components()
            .try_fold(root.try_clone()?, |parent, component| {
                open_folder(&parent, Path::new(component.as_os_str()))
            })
    }

    /// The entries of `dir`, each with its kind read without following it.
    pub(super) fn list<'a>(
        &self,
        dir: &'a Path,
    ) -> io::Result<impl Iterator<Item = io::Result<Listed>> + 'a> {
        let folder = self.folder(dir)?;
        let entries = Dir::read_from(&folder)?;
        Ok(entries.filter_map(move |entry| {
            let entry = entry.map(|entry| listed(&folder, dir, &entry));
            entry.map_err(io::Error::from).transpose()
        }))
    }

    /// Unlink the file or link `path` from its already opened `folder`.
    pub(super) fn unlink(folder: &OwnedFd, path: &Path) -> io::Result<()> {
        let name = path.file_name().unwrap_or_default();
        Ok(unlinkat(folder, name, AtFlags::empty())?)
    }

    /// Remove the empty folder `path`. The root goes by its own path, where
    /// `rmdir` refuses a link; anything below goes through its parent's handle.
    pub(super) fn remove_dir(&self, path: &Path) -> io::Result<()> {
        if path == self.root {
            return std::fs::remove_dir(path);
        }
        let folder = self.folder(path.parent().unwrap_or(path))?;
        let name = path.file_name().unwrap_or_default();
        Ok(unlinkat(&folder, name, AtFlags::REMOVEDIR)?)
    }
}
