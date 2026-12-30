//! Purpose: The steps of a tree removal where folders are reached by path.
//! Windows has no `openat`: a folder replaced by a junction (`mklink /J`, no
//! privilege needed) between its listing and the descent is still followed.

use std::path::{Path, PathBuf};
use std::{fs, io};

/// Windows removes a link to a folder differently from a link to a file.
pub(super) type LinkKind = fs::FileType;

/// One listed name: whether it is a folder, and how to unlink it.
pub(super) type Listed = (PathBuf, io::Result<(bool, LinkKind)>);

pub(super) struct Tree;

impl Tree {
    pub(super) const fn new(_root: &Path) -> Self {
        Self
    }

    #[expect(clippy::unused_self, reason = "the same shape as the Unix handle")]
    pub(super) fn list<'a>(
        &self,
        dir: &'a Path,
    ) -> io::Result<impl Iterator<Item = io::Result<Listed>> + 'a> {
        Ok(fs::read_dir(dir)?.map(|entry| {
            let entry = entry?;
            let kind = entry.file_type().map(|kind| (kind.is_dir(), kind));
            Ok((entry.path(), kind))
        }))
    }
}
