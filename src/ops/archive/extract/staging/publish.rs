//! Purpose: Merge staged entries and record completed publication before any later failure.

use super::{clash, existing, Partial};
use crate::utils::{open_regular_file, write_contents, CopyRules, FailedAt};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn merge(
    staged: &Path,
    destination: &Path,
    rename: impl FnMut(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let mut merge = Merge {
        staged,
        destination,
        rename,
        published: Vec::new(),
        changed: false,
    };
    merge.move_in(Path::new("")).map_err(|error| {
        if merge.changed {
            io::Error::new(
                error.kind(),
                Partial {
                    published: merge.published,
                    error,
                },
            )
        } else {
            error
        }
    })
}

struct Merge<'a, Rename> {
    staged: &'a Path,
    destination: &'a Path,
    rename: Rename,
    published: Vec<PathBuf>,
    changed: bool,
}

impl<Rename: FnMut(&Path, &Path) -> io::Result<()>> Merge<'_, Rename> {
    fn move_in(&mut self, relative: &Path) -> io::Result<()> {
        for entry in fs::read_dir(self.staged.join(relative))? {
            let entry = entry?;
            let relative = relative.join(entry.file_name());
            let target = self.destination.join(&relative);
            match existing(&target)? {
                Some(metadata) if metadata.is_dir() && entry.file_type()?.is_dir() => {
                    self.move_in(&relative)?;
                }
                Some(metadata) => return Err(clash(&relative, &metadata)),
                None => self
                    .publish(&entry, &relative, &target)
                    .map_err(FailedAt::for_path(&target))?,
            }
        }
        Ok(())
    }

    fn publish(&mut self, entry: &fs::DirEntry, relative: &Path, target: &Path) -> io::Result<()> {
        let source = entry.path();
        match (self.rename)(&source, target) {
            Ok(()) => {
                self.record(relative);
                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::Unsupported => {
                self.copy_entry(entry, relative, target)
            }
            Err(error) => Err(error),
        }
    }

    fn copy_entry(
        &mut self,
        entry: &fs::DirEntry,
        relative: &Path,
        target: &Path,
    ) -> io::Result<()> {
        if entry.file_type()?.is_dir() {
            self.copy_directory(&entry.path(), relative, target)
        } else {
            self.copy_file(&entry.path(), relative, target)
        }
    }

    fn copy_directory(&mut self, source: &Path, relative: &Path, target: &Path) -> io::Result<()> {
        let before = fs::metadata(source)?;
        create_directory(target)?;
        self.changed = true;
        let directory = open_directory(target)?;
        self.move_in(relative)?;
        restore_directory_metadata(&directory, &before)?;
        self.record(relative);
        fs::remove_dir(source)
    }

    fn copy_file(&mut self, source: &Path, relative: &Path, target: &Path) -> io::Result<()> {
        let input = open_regular_file(source)?;
        let mut output = create_file(target)?;
        self.changed = true;
        // Keep the staging source and report any incomplete output. Removing
        // a destination by name might take a replacement placed there by someone else.
        write_contents(&input, &mut output, CopyRules::MOVE)
            .map_err(|error| io::Error::new(error.kind(), format!("incomplete output: {error}")))?;
        self.record(relative);
        drop(input);
        fs::remove_file(source)
    }

    fn record(&mut self, relative: &Path) {
        self.changed = true;
        self.published.push(relative.to_path_buf());
    }
}

fn restore_directory_metadata(directory: &fs::File, source: &fs::Metadata) -> io::Result<()> {
    directory.set_times(
        fs::FileTimes::new()
            .set_accessed(source.accessed()?)
            .set_modified(source.modified()?),
    )?;
    directory.set_permissions(source.permissions())
}

fn create_file(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

#[cfg(unix)]
fn create_directory(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    fs::DirBuilder::new().mode(0o700).create(path)
}

#[cfg(not(unix))]
fn create_directory(path: &Path) -> io::Result<()> {
    fs::create_dir(path)
}

#[cfg(unix)]
fn open_directory(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{open, Mode, OFlags};

    let descriptor = open(
        path,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::DIRECTORY,
        Mode::empty(),
    )?;
    Ok(fs::File::from(descriptor))
}

#[cfg(windows)]
fn open_directory(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_WRITE_ATTRIBUTES,
    };

    fs::OpenOptions::new()
        .access_mode(FILE_WRITE_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

#[cfg(all(test, any(target_os = "linux", windows)))]
mod tests;
