//! Purpose: Drive sccache cleanup through the same preview and Run action as the dialog.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

use super::{assert_kept, clean, measured_row, write};
use crate::test_support::EnvVarsGuard;

const LABEL: &str = "sccache (>24h)";
const MARKER: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55\n#\n# This file is a cache directory tag created by sccache.\n";

pub(super) fn old_file(path: &Path) {
    write(path, b"cache");
    let old = SystemTime::now() - Duration::from_hours(48);
    fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(old).set_accessed(old))
        .unwrap();
}

fn entry(root: &Path, digit: char) -> PathBuf {
    let path = root
        .join("a/b")
        .join(format!("ab{}", digit.to_string().repeat(62)));
    old_file(&path);
    path
}

pub(super) fn cache(root: &Path) -> PathBuf {
    write(&root.join("CACHEDIR.TAG"), MARKER);
    entry(root, '0')
}

#[test]
fn sccache_only_offers_old_hashes_from_the_correct_bucket() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let _env = EnvVarsGuard::set(&[("SCCACHE_DIR", root)]);
    let obsolete = cache(root);
    let recent = entry(root, '1');
    fs::write(&recent, b"fresh").unwrap();
    let bad_hash = entry(root, 'z');
    let wrong_bucket = root.join("a/b").join("b".repeat(64));
    let unrelated = root.join("entry");
    old_file(&unrelated);
    old_file(&wrong_bucket);

    let mut row = measured_row(LABEL);
    assert_eq!(row.size().unwrap().bytes(), 5);
    assert!(!row.is_checked());
    row.toggle_checked();
    let app = clean(vec![row]);

    assert_eq!(app.status.to_string(), "Freed 5 B");
    assert!(!obsolete.exists());
    assert_kept(&recent, b"fresh");
    for path in [bad_hash, wrong_bucket, unrelated] {
        assert_kept(&path, b"cache");
    }
    assert_kept(&root.join("CACHEDIR.TAG"), MARKER);
}

#[test]
fn sccache_rechecks_directory_identity_before_deletion() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("custom");
    let _env = EnvVarsGuard::set(&[("SCCACHE_DIR", &root)]);
    let obsolete = cache(&root);
    let mut row = measured_row(LABEL);
    row.toggle_checked();
    fs::rename(&root, temp.path().join("original")).unwrap();
    cache(&root);

    let app = clean(vec![row]);

    assert!(app.status.to_string().contains("could not be removed"));
    assert_kept(&obsolete, b"cache");
}

#[test]
fn sccache_requires_its_own_marker_at_preview_and_run() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let _env = EnvVarsGuard::set(&[("SCCACHE_DIR", root)]);
    let obsolete = entry(root, '0');
    assert!(!measured_row(LABEL).exists());
    let tag = root.join("CACHEDIR.TAG");
    write(&tag, b"Signature: 8a477f597d28d172789f06886806bc55\n");
    assert!(!measured_row(LABEL).exists());
    write(&tag, MARKER);
    let mut row = measured_row(LABEL);
    row.toggle_checked();
    fs::remove_file(tag).unwrap();

    let app = clean(vec![row]);

    assert!(app.status.to_string().contains("could not be removed"));
    assert_kept(&obsolete, b"cache");
}

#[test]
fn sccache_skips_files_recently_used_or_locked_since_preview() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let _env = EnvVarsGuard::set(&[("SCCACHE_DIR", root)]);
    let busy = cache(root);
    let accessed = entry(root, '1');
    let modified = entry(root, '2');
    let mut row = measured_row(LABEL);
    assert_eq!(row.size().unwrap().bytes(), 15);
    row.toggle_checked();
    let handle = fs::File::open(&busy).unwrap();
    handle.lock().unwrap();
    fs::File::options()
        .write(true)
        .open(&accessed)
        .unwrap()
        .set_times(fs::FileTimes::new().set_accessed(SystemTime::now()))
        .unwrap();
    fs::write(&modified, b"active").unwrap();

    let app = clean(vec![row]);

    drop(handle);
    assert_eq!(app.status.to_string(), "Freed 0 B");
    assert_kept(&busy, b"cache");
    assert_kept(&accessed, b"cache");
    assert_kept(&modified, b"active");
}

#[cfg(unix)]
#[test]
fn sccache_never_follows_a_link_to_a_bucket_file_or_tag() {
    use std::os::unix::fs::symlink;
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("custom");
    let _env = EnvVarsGuard::set(&[("SCCACHE_DIR", &root)]);
    let obsolete = cache(&root);
    let other = temp.path().join("other");
    let outside = cache(&other);
    let tag = root.join("CACHEDIR.TAG");
    fs::remove_file(&tag).unwrap();
    symlink(other.join("CACHEDIR.TAG"), &tag).unwrap();
    assert!(!measured_row(LABEL).exists());
    fs::remove_file(&tag).unwrap();
    write(&tag, MARKER);
    symlink(&outside, root.join("a/b").join("ab".repeat(32))).unwrap();
    let hard_link = entry(&root, '2');
    fs::hard_link(&hard_link, temp.path().join("keep")).unwrap();
    let mut row = measured_row(LABEL);
    assert_eq!(row.size().unwrap().bytes(), 5);
    row.toggle_checked();
    fs::rename(root.join("a"), root.join("original")).unwrap();
    symlink(other.join("a"), root.join("a")).unwrap();

    clean(vec![row]);

    assert_kept(&outside, b"cache");
    assert_kept(&obsolete, b"cache");
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn sccache_without_a_variable_obeys_the_xdg_cache_location() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("sccache");
    let obsolete = cache(&root);
    let _env = EnvVarsGuard::set(&[
        ("SCCACHE_DIR", Path::new("")),
        ("XDG_CACHE_HOME", temp.path()),
    ]);
    let mut row = measured_row(LABEL);
    assert_eq!(row.path, root);
    row.toggle_checked();
    clean(vec![row]);
    assert!(!obsolete.exists());
    assert_kept(&root.join("CACHEDIR.TAG"), MARKER);
}
