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

// Windows uses creation time for directory identity. Rapid replacements can
// share a clock tick or inherit the old timestamp through NTFS tunneling.
#[cfg(windows)]
fn mark_replacement(path: &std::path::Path) {
    use std::os::windows::fs::{FileTimesExt, OpenOptionsExt};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_WRITE_ATTRIBUTES,
    };

    let times = fs::FileTimes::new().set_created(SystemTime::UNIX_EPOCH);
    fs::File::options()
        .access_mode(FILE_WRITE_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .unwrap()
        .set_times(times)
        .unwrap();
    assert_eq!(
        path.metadata().unwrap().created().unwrap(),
        SystemTime::UNIX_EPOCH
    );
}

#[test]
fn rechecking_the_cache_root_and_both_hash_buckets_prevents_replacement() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("cache");
    let file = cache(&root);
    let scanned = scan(&root).unwrap();
    let object = &scanned.objects[0];
    let cutoff = object.last_used + std::time::Duration::from_secs(1);
    let remove = || scanned.remove(object, cutoff);
    let bucket = root.join("a/b");
    let original = root.join("original");
    fs::rename(&bucket, &original).unwrap();
    assert_eq!(remove().unwrap(), 0);

    // Keep the object itself unchanged, so only the bucket guard can save it.
    fs::create_dir(&bucket).unwrap();
    fs::rename(original.join(file.file_name().unwrap()), &file).unwrap();
    #[cfg(windows)]
    mark_replacement(&bucket);
    assert_eq!(remove().unwrap(), 0);
    assert_kept(&file, b"cache");

    fs::rename(&root, temp.path().join("other")).unwrap();
    cache(&root);
    #[cfg(windows)]
    mark_replacement(&root);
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

#[test]
fn scan_and_remove_propagate_directory_and_bucket_errors() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let file = cache(root);
    let scanned = scan(root).unwrap();
    assert!(scan(&root.join("missing-sccache-root")).is_err());
    // Replace the second bucket with a regular file to fail bucket traversal during remove.
    let bucket_b = root.join("a/b");
    let moved = root.join("a/b-saved");
    fs::rename(&bucket_b, &moved).unwrap();
    fs::write(&bucket_b, b"not a dir").unwrap();
    assert_eq!(
        scanned
            .remove(&scanned.objects[0], SystemTime::now())
            .unwrap(),
        0
    );
    assert!(scan(root).unwrap().objects.is_empty());
    fs::remove_file(&bucket_b).unwrap();
    fs::rename(&moved, &bucket_b).unwrap();
    // Remove root after scanning so Cache::remove skips removal safely.
    fs::remove_dir_all(root).unwrap();
    assert_eq!(
        scanned
            .remove(&scanned.objects[0], SystemTime::now())
            .unwrap(),
        0
    );
    drop(file);
}
