//! Purpose: Prepare a private extraction and preserve its remainder on a partial merge.

use super::{rename, staging};
use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

const CONTENTS: &str = "contents";

enum Publication {
    New,
    Merge,
}

pub(super) struct Stage {
    directory: TempDir,
    destination: PathBuf,
    publication: Publication,
}

impl Stage {
    pub(super) fn prepare(destination: &Path) -> io::Result<Self> {
        let (staging_parent, destination, publication) = match fs::symlink_metadata(destination) {
            Ok(_) => (destination, destination.to_path_buf(), Publication::Merge),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let (parent, name) = destination
                    .parent()
                    .zip(destination.file_name())
                    .ok_or(error)?;
                (parent, parent.join(name), Publication::New)
            }
            Err(error) => return Err(error),
        };
        fs::create_dir_all(staging_parent)?;
        let directory = tempfile::Builder::new()
            .prefix(".ffm-extract")
            .tempdir_in(staging_parent)?;
        let staging = Self {
            directory,
            destination,
            publication,
        };
        fs::create_dir(staging.contents())?;
        Ok(staging)
    }

    pub(super) fn contents(&self) -> PathBuf {
        self.directory.path().join(CONTENTS)
    }

    pub(super) fn publish(self, archive: &str) -> io::Result<()> {
        let contents = self.contents();
        let result = match self.publication {
            Publication::New => publish_new(&contents, &self.destination, rename::exclusive),
            Publication::Merge => staging::settle(&contents, &self.destination),
        };
        self.finish(archive, result)
    }

    fn finish(self, archive: &str, result: io::Result<()>) -> io::Result<()> {
        let Err(error) = result else {
            return Ok(());
        };
        match error.downcast::<staging::Partial>() {
            Ok(partial) => Err(io::Error::other(Recovery {
                archive: archive.to_owned(),
                remaining: self.directory.keep().join(CONTENTS),
                partial,
            })),
            Err(error) => Err(io::Error::other(format!("{archive}: {error}"))),
        }
    }
}

fn publish_new(
    contents: &Path,
    destination: &Path,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    staging::plain_tree(contents)?;
    match rename(contents, destination) {
        Err(error) if error.kind() == io::ErrorKind::Unsupported => {
            fs::create_dir(destination)?;
            staging::settle(contents, destination)
        }
        result => result,
    }
}

#[derive(Debug)]
pub(super) struct Recovery {
    archive: String,
    remaining: PathBuf,
    partial: staging::Partial,
}

impl Recovery {
    pub(super) fn of(error: &io::Error) -> Option<&Self> {
        error.get_ref()?.downcast_ref()
    }

    pub(super) fn published(&self) -> &[PathBuf] {
        self.partial.published()
    }
}

impl fmt::Display for Recovery {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{}: {}; remaining files in {}",
            self.archive,
            self.partial,
            self.remaining.display(),
        )
    }
}

impl std::error::Error for Recovery {}

#[cfg(test)]
mod tests;
