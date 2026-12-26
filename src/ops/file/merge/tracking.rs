//! Purpose: Track recursion and published entries while merging into an existing directory.

use std::{
    fmt, io,
    path::{Path, PathBuf},
};

use crate::utils::LinkPolicy;

#[derive(Default)]
pub(super) struct MergeGuard {
    pub(super) entered: Vec<PathBuf>,
    output: Option<PathBuf>,
    pub(super) published: bool,
}

impl MergeGuard {
    pub(super) fn new(source: &Path, dest: &Path, links: LinkPolicy) -> Self {
        if links == LinkPolicy::Recreate {
            return Self::default();
        }
        Self {
            entered: source.canonicalize().ok().into_iter().collect(),
            output: dest.canonicalize().ok(),
            published: false,
        }
    }

    pub(super) fn check(&self, source: &Path) -> io::Result<PathBuf> {
        let real = source.canonicalize()?;
        if self
            .output
            .as_ref()
            .is_some_and(|out| real.starts_with(out) || out.starts_with(&real))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} leads into the copy itself", source.display()),
            ));
        }
        if self.entered.iter().any(|open| open.starts_with(&real)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("symbolic link loop at {}", source.display()),
            ));
        }
        Ok(real)
    }

    pub(super) fn report(&self, error: io::Error) -> io::Error {
        if self.published && crate::progress::is_transfer_cancellation(&error) {
            return io::Error::new(io::ErrorKind::Interrupted, PartialMerge);
        }
        error
    }
}

#[derive(Debug)]
pub(in crate::ops::file) struct PartialMerge;

impl PartialMerge {
    pub(in crate::ops::file) fn is_in(error: &io::Error) -> bool {
        error
            .get_ref()
            .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Self>)
    }
}

impl fmt::Display for PartialMerge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("transfer cancelled after publishing part of the folder")
    }
}

impl std::error::Error for PartialMerge {}
