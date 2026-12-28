//! Filesystem side effects that need more care than a single `std::fs` call.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use tempfile::NamedTempFile;

mod copy;
mod moving;
mod remove_moved;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub use copy::open_folder;
pub use copy::{copy_entry, Purpose};
#[cfg(test)]
pub use moving::FORCE_RENAME_FAILURE;
pub use moving::{move_entry, Moved};
#[cfg(test)]
pub use remove_moved::{remove_moved, FORCE_REMOVAL_REFUSAL};

/// Remove `path` without ever following a final symlink.
///
/// `remove_dir_all` on a link-to-directory deletes the *target* tree, so every
/// branch below is decided from one `symlink_metadata` call — never from an
/// `is_dir()`/`exists()` probe, which follows the link and re-stats the path.
/// Reading the metadata also keeps dangling links removable.
pub fn remove_entry(path: &Path, recursive: bool) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;

    #[cfg(windows)]
    if std::os::windows::fs::FileTypeExt::is_symlink_dir(&meta.file_type()) {
        return fs::remove_dir(path);
    }

    if meta.is_dir() {
        return if recursive {
            fs::remove_dir_all(path)
        } else {
            fs::remove_dir(path)
        };
    }

    fs::remove_file(path)
}

/// Overwrite an existing regular file with `content` through a temp file plus
/// rename.
///
/// A plain `fs::write` that fails halfway leaves the file truncated; going
/// through a rename makes the replacement all-or-nothing and lets the caller
/// report the failure instead of silently claiming success.
pub fn write_replaced(path: &Path, content: impl AsRef<[u8]>) -> io::Result<()> {
    let meta = ensure_replaceable_regular_file(path)?;

    // A relative path like "f.txt" has an empty parent, which is the cwd.
    let mut temp = NamedTempFile::new_in(parent_dir(path))?;

    // Carry the replaced file's mode over *before* the content lands, so a 0600
    // file's replacement never briefly exists at the process umask.
    temp.as_file().set_permissions(meta.permissions())?;
    temp.write_all(content.as_ref())?;
    temp.persist(path).map(|_| ()).map_err(|e| e.error)
}

fn parent_dir(path: &Path) -> &Path {
    path.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn ensure_replaceable_regular_file(path: &Path) -> io::Result<fs::Metadata> {
    if path.file_name().is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("path has no file name: {}", path.display()),
        ));
    }

    // Only a regular file may be replaced. `symlink_metadata` (never
    // `metadata`) so a symlink is seen as a symlink: renaming over one silently
    // destroys the link, and the content just read came from wherever it
    // pointed — possibly outside the server root.
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "not a regular file, refusing to replace: {}",
                path.display()
            ),
        ));
    }

    // On Windows a read-only destination refuses `MoveFileExW` and a read-only
    // temp file refuses cleanup on drop; refuse up front before creating a temp.
    #[cfg(not(unix))]
    if meta.permissions().readonly() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("file is marked read-only: {}", path.display()),
        ));
    }
    Ok(meta)
}

/// Visit each direct child file name in `dir`, doing nothing when unreadable.
pub fn visit_child_names(dir: &Path, mut visit: impl FnMut(std::ffi::OsString)) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        visit(entry.file_name());
    }
}

/// Set or clear the read-only flag without widening access.
pub fn apply_readonly(path: &Path, readonly: bool) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const ALL_WRITE_BITS: u32 = 0o222;
        const OWNER_WRITE_BIT: u32 = 0o200;

        // `Permissions::set_readonly(false)` ORs in 0o222 — it would hand group
        // and world write access to a 0600 file. Touch the owner bit only.
        let mode = fs::metadata(path)?.permissions().mode();
        let new_mode = if readonly {
            mode & !ALL_WRITE_BITS
        } else {
            mode | OWNER_WRITE_BIT
        };
        fs::set_permissions(path, fs::Permissions::from_mode(new_mode))
    }
    #[cfg(not(unix))]
    {
        let mut perms = fs::metadata(path)?.permissions();
        perms.set_readonly(readonly);
        fs::set_permissions(path, perms)
    }
}

/// Copies a validated entry into `dest_dir`/`target`, honoring `recursive` for directories.
pub fn copy_entry_into(
    source: &Path,
    dest_dir: &Path,
    target: &Path,
    recursive: bool,
) -> Result<(), String> {
    let meta = fs::symlink_metadata(source).map_err(|e| e.to_string())?;
    if meta.is_dir() && !recursive {
        return Err("cannot copy directory without recursive=true".to_owned());
    }
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    copy_entry(source, target, Purpose::Copy).map_err(|e| e.to_string())
}

/// Reads an optional UTF-8 config/store file, distinguishing `NotFound` from other errors.
pub fn read_optional_string(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Creates parents and persists a store file atomically (using `create_new` when absent).
pub fn save_store_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.with_file_name(""))?;
    if fs::symlink_metadata(path).is_ok() {
        write_replaced(path, bytes)
    } else {
        write_new_file(path, bytes)
    }
}

/// Reads a bounded non-empty secret token from `path` (at most 4 KiB).
pub fn read_bounded_token(path: &Path) -> Result<String, String> {
    use std::io::Read as _;
    let file = fs::File::open(path)
        .map_err(|err| format!("failed to open --token-file `{}`: {err}", path.display()))?;
    let mut raw = String::new();
    file.take(4096)
        .read_to_string(&mut raw)
        .map_err(|err| format!("failed to read --token-file `{}`: {err}", path.display()))?;
    let trimmed = raw.trim().to_owned();
    if trimmed.is_empty() {
        return Err(format!("token file `{}` is empty", path.display()));
    }
    Ok(trimmed)
}

/// Writes a brand-new file using `create_new(true)`.
pub fn write_new_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)
}
