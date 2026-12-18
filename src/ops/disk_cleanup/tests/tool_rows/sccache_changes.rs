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

#[test]
fn linked_cache_roots_are_never_candidates() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("cache");
    cache(&root);
    let alias = temp.path().join("alias");
    crate::test_support::make_dir_link(&root, &alias).unwrap();
    assert!(scan(&alias).is_err());
    #[cfg(target_os = "linux")]
    assert!(scan(&alias.join("../cache")).is_err());
}

#[test]
fn malformed_names_do_not_count_as_cache_objects() {
    #[cfg(unix)]
    let name = {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::OsStr::from_bytes(b"\xff").to_owned()
    };
    #[cfg(windows)]
    let name = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xD800])
    };
    let temp = TempDir::new().unwrap();
    cache(temp.path());
    let invalid = temp.path().join("a/b").join(name);
    let result = fs::write(&invalid, b"unknown");
    #[cfg(unix)]
    if !crate::test_support::filesystem::non_unicode_name(result).unwrap() {
        assert_eq!(scan(temp.path()).unwrap().objects.len(), 1);
        return;
    }
    #[cfg(windows)]
    result.unwrap();
    assert_eq!(scan(temp.path()).unwrap().objects.len(), 1);
    assert_kept(&invalid, b"unknown");
}

#[test]
fn reject_invalid_roots_and_preserve_non_files_and_changed_contents() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let file = cache(root);
    assert!(scan(&file).is_err());
    let folder = root.join("a/b").join("ab".repeat(32));
    fs::create_dir(&folder).unwrap();
    let scanned = scan(root).unwrap();
    assert_eq!(scanned.objects.len(), 1);
    fs::write(&file, b"replacement").unwrap();
    assert_eq!(
        scanned
            .remove(&scanned.objects[0], SystemTime::now())
            .unwrap(),
        0
    );
    assert_kept(&file, b"replacement");
    assert!(folder.is_dir());
}
