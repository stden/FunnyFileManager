//! Purpose: Find and validate opt-in cleanup candidates in the active local folder.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use file_id::FileId;

use crate::models::{CandidateState, CleanupCandidate, CleanupKind, TempScope};

use super::{build, size_of};

// https://bford.info/cachedir/
const TAG_HEADER: &[u8; 43] = b"Signature: 8a477f597d28d172789f06886806bc55";

pub(in crate::ops::disk_cleanup) fn candidates(
    folder: &Path,
    existing: &[CleanupCandidate],
) -> io::Result<Vec<CleanupCandidate>> {
    let root_id = directory_id(folder)
        .ok_or_else(|| io::Error::other("Cleanup requires a real project directory"))?;
    let root = fs::canonicalize(folder)?;
    require_directory(&root, root_id)?;
    let mut rows = tagged_caches(&root, existing)?;
    rows.push(row(
        "Coverage profiles",
        root,
        CleanupKind::Temp(TempScope::CoverageProfiles(root_id)),
    ));
    Ok(rows)
}

fn offered_ids(root: &Path, existing: &[CleanupCandidate]) -> HashSet<FileId> {
    existing
        .iter()
        .filter(|row| matches!(row.kind, CleanupKind::Path | CleanupKind::BuildCache { .. }))
        .map(|row| root.join(&row.path))
        .filter_map(|path| directory_id(&path))
        .collect()
}

fn tagged_caches(root: &Path, existing: &[CleanupCandidate]) -> io::Result<Vec<CleanupCandidate>> {
    let mut already_offered = offered_ids(root, existing);
    let mut caches = Vec::new();
    let mut offer = |path: PathBuf, child: bool| {
        let Some(id) = directory_id(&path) else {
            return;
        };
        if !already_offered.insert(id) {
            return;
        }
        if let Some(tool) = build::tool(&path) {
            caches.push(CleanupCandidate::build_cache(tool, path));
        } else if child && valid_tag(&path.join("CACHEDIR.TAG")) {
            caches.push(row(
                "Tagged project cache",
                path,
                CleanupKind::TaggedCache(id),
            ));
        }
    };
    offer(root.to_owned(), false);
    if directory_id(&root.join(".cache")).is_some() {
        offer(root.join(".cache/sccache"), false);
    }
    for entry in fs::read_dir(root)? {
        offer(entry?.path(), true);
    }
    caches.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    Ok(caches)
}

const fn row(label: &'static str, path: PathBuf, kind: CleanupKind) -> CleanupCandidate {
    CleanupCandidate {
        label,
        path,
        kind,
        state: CandidateState::Absent,
    }
}

pub(super) fn remove_cache(path: &Path, id: FileId) -> io::Result<u64> {
    check_cache(path, id)?;
    let size = size_of(path)?;
    check_cache(path, id)?;
    fs::remove_dir_all(path).map(|()| size)
}

fn check_cache(path: &Path, id: FileId) -> io::Result<()> {
    is_tagged_cache(path, id)
        .then_some(())
        .ok_or_else(|| io::Error::other("Project cache directory or tag has changed"))
}

pub(super) fn measure_cache(path: &Path, id: FileId) -> io::Result<Option<u64>> {
    is_tagged_cache(path, id).then(|| size_of(path)).transpose()
}

fn is_tagged_cache(path: &Path, id: FileId) -> bool {
    same_directory(path, id) && valid_tag(&path.join("CACHEDIR.TAG"))
}

fn valid_tag(path: &Path) -> bool {
    if !fs::symlink_metadata(path).is_ok_and(|metadata| regular_file(&metadata)) {
        return false;
    }
    open_tag(path).is_ok_and(|mut file| {
        let mut header = [0; TAG_HEADER.len()];
        file.metadata()
            .is_ok_and(|metadata| regular_file(&metadata))
            && file.read_exact(&mut header).is_ok()
            && &header == TAG_HEADER
    })
}

#[cfg(unix)]
pub(super) fn open_tag(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{open, Mode, OFlags};
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    Ok(open(path, flags, Mode::empty()).map(fs::File::from)?)
}

#[cfg(windows)]
pub(super) fn open_tag(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
    fs::File::options()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

#[cfg(not(any(unix, windows)))]
pub(super) fn open_tag(path: &Path) -> io::Result<fs::File> {
    fs::File::open(path)
}

pub(super) fn require_directory(path: &Path, id: FileId) -> io::Result<()> {
    same_directory(path, id)
        .then_some(())
        .ok_or_else(|| io::Error::other("Cleanup directory changed"))
}

pub(super) fn same_directory(path: &Path, id: FileId) -> bool {
    directory_id(path) == Some(id)
}

pub(super) fn directory_id(path: &Path) -> Option<FileId> {
    let metadata = fs::symlink_metadata(path).ok()?;
    (metadata.is_dir() && !is_link(&metadata))
        .then(|| file_id::get_file_id(path).ok())
        .flatten()
}

pub(super) fn regular_file(metadata: &fs::Metadata) -> bool {
    metadata.is_file() && !is_link(metadata)
}

#[cfg(windows)]
fn is_link(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(metadata: &fs::Metadata) -> bool {
    metadata.is_symlink()
}
