//! Purpose: Trim reproducible Cargo intermediates under the Cargo build lock.
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[path = "cargo_cache/scan.rs"]
mod scan;
#[cfg(test)]
#[path = "cargo_cache/tests.rs"]
mod tests;

struct Root {
    device: u64,
    owner: u32,
}

#[cfg(target_os = "linux")]
fn check_owner(owner: u32, user: u32) -> io::Result<()> {
    if owner != user {
        return Err(io::Error::other("Cargo cache belongs to another user"));
    }
    Ok(())
}

impl Root {
    fn validate(path: &Path) -> io::Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() || path.parent().is_none() || path.canonicalize()? != path {
            return Err(io::Error::other(
                "Expected an absolute Cargo target directory",
            ));
        }
        #[cfg(target_os = "linux")]
        check_owner(meta.uid(), fs::metadata("/proc/self")?.uid())?;
        let root = Self {
            device: meta.dev(),
            owner: meta.uid(),
        };
        let tag = b"Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n";
        if root.marker(&path.join("CACHEDIR.TAG"), tag)
            || root.marker(&path.join(".rustc_info.json"), br#"{"rustc_fingerprint":"#)
        {
            Ok(root)
        } else {
            Err(io::Error::other("Missing Cargo cache marker"))
        }
    }

    fn marker(&self, path: &Path, prefix: &[u8]) -> bool {
        let mut bytes = vec![0; prefix.len()];
        self.file(path).is_some()
            && File::open(path)
                .and_then(|mut file| file.read_exact(&mut bytes))
                .is_ok()
            && bytes == prefix
    }

    fn belongs(&self, m: &Metadata) -> bool {
        m.dev() == self.device && m.uid() == self.owner && m.mode() & 0o022 == 0
    }

    fn directory(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && self.belongs(&m))
    }

    fn file(&self, path: &Path) -> Option<Metadata> {
        fs::symlink_metadata(path)
            .ok()
            .filter(|m| m.is_file() && m.nlink() == 1 && self.belongs(m))
    }
}

struct Candidate {
    directory: PathBuf,
    files: Vec<(PathBuf, Metadata)>,
    session: bool,
}

impl Candidate {
    fn bytes(&self) -> u64 {
        self.files.iter().map(|(_, m)| m.len()).sum()
    }

    fn newest(&self) -> Option<SystemTime> {
        self.files
            .iter()
            .try_fold(SystemTime::UNIX_EPOCH, |time, (_, m)| {
                Some(time.max(m.modified().ok()?).max(m.accessed().ok()?))
            })
    }

    fn unchanged(&self, root: &Root, pinned: &Path) -> io::Result<bool> {
        for (name, original) in &self.files {
            let Some(m) = root.file(&pinned.join(name)) else {
                return Ok(false);
            };
            if m.ino() != original.ino()
                || m.len() != original.len()
                || m.modified()? != original.modified()?
                || m.accessed()? != original.accessed()?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn remove(&self, root: &Root) -> io::Result<u64> {
        let directory = &self.directory;
        if !root.directory(directory) || directory.canonicalize()? != *directory {
            return Ok(0);
        }
        #[cfg(target_os = "linux")]
        let handle = File::open(directory)?;
        #[cfg(target_os = "linux")]
        let pinned = {
            use std::os::fd::AsRawFd;
            PathBuf::from(format!("/proc/self/fd/{}", handle.as_raw_fd()))
        };
        #[cfg(not(target_os = "linux"))]
        let pinned = directory.clone();
        if !self.unchanged(root, &pinned)? {
            return Ok(0);
        }
        for (name, _) in &self.files {
            fs::remove_file(pinned.join(name))?;
        }
        if self.session {
            fs::remove_dir(directory)?;
        }
        Ok(self.bytes())
    }
}

/// Returns (eligible file bytes, planned or actually unlinked bytes).
/// Each profile has its own budget and non-blocking Cargo lock.
pub(super) fn prune(
    path: &Path,
    cutoff: SystemTime,
    keep: u64,
    apply: bool,
) -> io::Result<(u64, u64)> {
    let root = Root::validate(path)?;
    let mut totals = (0, 0);
    for name in ["debug", "release"] {
        let profile = path.join(name);
        let lock_path = profile.join(".cargo-lock");
        if !root.directory(&profile) || root.file(&lock_path).is_none() {
            continue;
        }
        let lock = File::open(&lock_path)?;
        if lock.try_lock().is_err() {
            continue;
        }
        let items = scan::profile(&root, &profile)?;
        let size = items.iter().map(Candidate::bytes).sum::<u64>();
        totals.0 += size;
        if size > keep {
            totals.1 += trim(&root, items, cutoff, size - keep, apply)?;
        }
        // Closing alone is not enough: a child forked meanwhile holds a copy of
        // the descriptor, and the lock with it, until it starts its program.
        lock.unlock()?;
    }
    Ok(totals)
}

fn trim(
    root: &Root,
    mut items: Vec<Candidate>,
    cutoff: SystemTime,
    excess: u64,
    apply: bool,
) -> io::Result<u64> {
    items.retain(|c| c.newest().is_some_and(|t| t < cutoff));
    items.sort_by_cached_key(Candidate::newest);
    let mut removed = 0;
    for item in items {
        if removed >= excess {
            break;
        }
        removed += if apply {
            item.remove(root)?
        } else {
            item.bytes()
        };
    }
    Ok(removed)
}
