//! Purpose: Exercise cache preview and removal against disposable directory fixtures.

use super::{cutoff, measure, remove, tool, CleanupOutcome};
use crate::models::{BuildCache, CleanupCandidate, CleanupKind};
use std::fs::{self, File, FileTimes};
use std::io;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use tempfile::TempDir;

const SCCACHE_TAG: &str = "Signature: 8a477f597d28d172789f06886806bc55\n#\n\
    # This file is a cache directory tag created by sccache.\n";

fn age(path: &Path) -> io::Result<()> {
    let old = SystemTime::now() - Duration::from_hours(48);
    File::options()
        .write(true)
        .open(path)?
        .set_times(FileTimes::new().set_modified(old).set_accessed(old))
}

#[test]
fn sccache_preview_removes_old_objects_but_preserves_new_ones() -> io::Result<()> {
    let temp = TempDir::new()?;
    let root = temp.path().canonicalize()?;
    let tag = root.join("CACHEDIR.TAG");
    fs::write(&tag, SCCACHE_TAG)?;
    assert_eq!(tool(&root), Some(BuildCache::Sccache));
    let bucket = root.join("a/b");
    fs::create_dir_all(&bucket)?;
    let old = bucket.join(format!("ab{}", "0".repeat(62)));
    let next = bucket.join(format!("ab{}", "1".repeat(62)));
    fs::write(&old, b"stale")?;
    age(&old)?;
    fs::write(&next, b"fresh")?;

    let mut row = CleanupCandidate::build_cache(BuildCache::Sccache, root.clone());
    assert_eq!(measure(&mut row, BuildCache::Sccache)?, Some(5));
    assert!(old.is_file(), "preview must not remove objects");
    let CleanupKind::BuildCache { tool, preview } = row.kind else {
        return Err(io::Error::other("expected a build cache row"));
    };
    let mut outcome = CleanupOutcome::default();
    remove(&root, tool, preview, &mut outcome)?;
    assert_eq!(outcome.freed.bytes(), 5);
    assert_eq!(outcome.failures, 0);
    assert!(!old.exists());
    assert!(next.is_file());
    assert!(tag.is_file());
    assert_eq!(measure(&mut row, BuildCache::Sccache)?, None);
    Ok(())
}

#[test]
fn preview_requires_a_directory_and_removal_requires_a_matching_preview() -> io::Result<()> {
    let temp = TempDir::new()?;
    let root = temp.path().canonicalize()?;
    let missing = root.join("missing");
    assert_eq!(tool(&missing), None);
    fs::write(root.join("CACHEDIR.TAG"), b"another cache tag")?;
    assert_eq!(tool(&root), None);
    let mut row = CleanupCandidate::build_cache(BuildCache::Sccache, missing.clone());
    assert_eq!(measure(&mut row, BuildCache::Sccache)?, None);
    let mut outcome = CleanupOutcome::default();
    assert!(remove(&root, BuildCache::Sccache, None, &mut outcome).is_err());
    let id = super::project::directory_id(&root)
        .ok_or_else(|| io::Error::other("fixture directory has no ID"))?;
    let preview = Some((id, SystemTime::now()));
    assert!(remove(&missing, BuildCache::Sccache, preview, &mut outcome).is_err());
    assert!(remove(&root, BuildCache::Sccache, preview, &mut outcome).is_err());
    assert!(cutoff(SystemTime::UNIX_EPOCH, Duration::MAX).is_err());
    Ok(())
}

#[cfg(unix)]
fn write_cargo_markers(root: &Path) -> io::Result<()> {
    fs::write(
        root.join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n",
    )?;
    assert_eq!(tool(root), Some(BuildCache::Cargo));
    fs::write(
        root.join(".rustc_info.json"),
        br#"{"rustc_fingerprint":42}"#,
    )?;
    assert_eq!(tool(root), Some(BuildCache::Cargo));
    Ok(())
}

#[cfg(unix)]
fn cargo_outputs(root: &Path) -> io::Result<(PathBuf, PathBuf, PathBuf)> {
    let build = root.join("debug/build/demo/0123456789abcdef");
    let out = build.join("out");
    fs::create_dir_all(&out)?;
    File::create(root.join("debug/.cargo-lock"))?;
    let old = out.join("libdemo-0123456789abcdef.rlib");
    fs::write(&old, b"stale")?;
    age(&old)?;
    let binary = root.join("debug/app");
    fs::write(&binary, b"keep")?;
    age(&binary)?;
    Ok((build, old, binary))
}

#[cfg(unix)]
#[test]
fn cargo_preview_and_removal_count_only_eligible_intermediates() -> io::Result<()> {
    let temp = TempDir::new()?;
    let root = temp.path().canonicalize()?;
    write_cargo_markers(&root)?;

    let (build, old, binary) = cargo_outputs(&root)?;

    let mut row = CleanupCandidate::build_cache(BuildCache::Cargo, root.clone());
    assert_eq!(measure(&mut row, BuildCache::Cargo)?, None);
    fs::create_dir(build.join("fingerprint"))?;
    assert_eq!(measure(&mut row, BuildCache::Cargo)?, Some(5));
    assert!(old.is_file());
    let CleanupKind::BuildCache { tool, preview } = row.kind else {
        return Err(io::Error::other("expected a build cache row"));
    };
    let mut outcome = CleanupOutcome::default();
    remove(&root, tool, preview, &mut outcome)?;
    assert_eq!(outcome.freed.bytes(), 5);
    assert_eq!(outcome.failures, 0);
    assert!(!old.exists());
    assert!(binary.is_file());
    assert_eq!(measure(&mut row, BuildCache::Cargo)?, None);
    Ok(())
}

#[test]
fn malformed_cache_tags_and_changed_directories_are_rejected() -> io::Result<()> {
    let temp = TempDir::new()?;
    let root = temp.path();
    fs::write(root.join("CACHEDIR.TAG"), b"created by sccache.\xff")?;
    assert_eq!(tool(root), None);
    let id = super::project::directory_id(root).unwrap();
    let child = root.join("child");
    fs::create_dir(&child)?;
    assert!(super::project::require_directory(&child, id).is_err());
    Ok(())
}
