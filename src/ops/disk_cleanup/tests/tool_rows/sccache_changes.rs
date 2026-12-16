//! Purpose: Guard the cache cutoff and handle changes between scan and removal.
use super::{assert_kept, sccache::cache};
use crate::ops::sccache::scan;
use std::fs;
use std::time::SystemTime;
use tempfile::TempDir;

#[test]
fn the_cutoff_is_exclusive_and_a_vanished_object_frees_nothing() {
    let temp = TempDir::new().unwrap();
    let path = cache(temp.path());
    let scanned = scan(temp.path()).unwrap();
    let object = &scanned.objects[0];
    assert_eq!(scanned.remove(object, object.last_used).unwrap(), 0);
    assert_kept(&path, b"cache");
    fs::remove_file(path).unwrap();
    assert_eq!(scanned.remove(object, SystemTime::now()).unwrap(), 0);
}

#[test]
fn rechecking_the_cache_root_and_both_hash_buckets_prevents_replacement() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("cache");
    let file = cache(&root);
    let scanned = scan(&root).unwrap();
    let remove = || scanned.remove(&scanned.objects[0], SystemTime::now());
    fs::rename(root.join("a/b"), root.join("original")).unwrap();
    assert_eq!(remove().unwrap(), 0);
    cache(&root);
    assert_eq!(remove().unwrap(), 0);
    assert_kept(&file, b"cache");
    fs::rename(&root, temp.path().join("other")).unwrap();
    cache(&root);
    assert!(remove().is_err());
    assert_kept(&file, b"cache");
}

#[cfg(unix)]
#[test]
fn non_utf8_entries_and_linked_cache_roots_are_never_candidates() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("cache");
    cache(&root);
    let invalid = root.join("a/b").join(OsStr::from_bytes(b"\xff"));
    fs::write(&invalid, b"unknown").unwrap();
    assert_eq!(scan(&root).unwrap().objects.len(), 1);
    let alias = temp.path().join("alias");
    symlink(&root, &alias).unwrap();
    assert!(scan(&alias).is_err());
    #[cfg(target_os = "linux")]
    assert!(scan(&alias.join("../cache")).is_err());
    assert_kept(&invalid, b"unknown");
}
