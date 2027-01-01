//! Purpose: Handle age cutoffs, symlinks, and cleanup failures in `%TEMP%` pruning.

use std::fs::{self, File, FileTimes};

use super::*;

fn set_age(path: &Path, age_secs: u64) {
    let time = SystemTime::now() - Duration::from_secs(age_secs);
    let mut opts = File::options();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        if path.is_dir() {
            opts.access_mode(0x0100).custom_flags(0x0200_0000);
        } else {
            opts.write(true);
        }
    }
    #[cfg(not(windows))]
    {
        if path.is_dir() {
            opts.read(true);
        } else {
            opts.write(true);
        }
    }
    opts.open(path)
        .and_then(|file| file.set_times(FileTimes::new().set_modified(time)))
        .expect("set_times");
}

#[test]
fn skips_fresh_files_preserves_parents_and_cleans_only_stale_entries() {
    let root = tempfile::tempdir().unwrap();
    let old_dir = root.path().join("old_dir");
    let mixed_dir = root.path().join("mixed_dir");
    fs::create_dir_all(&old_dir).unwrap();
    fs::create_dir_all(&mixed_dir).unwrap();
    let stale_in_old = old_dir.join("stale.tmp");
    let stale_in_mixed = mixed_dir.join("stale.tmp");
    let fresh_in_mixed = mixed_dir.join("fresh.tmp");
    fs::write(&stale_in_old, b"abcd").unwrap();
    fs::write(&stale_in_mixed, b"efgh").unwrap();
    fs::write(&fresh_in_mixed, b"keep").unwrap();
    for p in [&stale_in_old, &stale_in_mixed, &old_dir, &mixed_dir] {
        set_age(p, 48 * 3600);
    }
    assert_eq!(measure_dir_bytes(root.path(), 100).bytes(), 12);
    let cutoff = SystemTime::now() - Duration::from_hours(24);
    assert_eq!(
        clean_temp_dir_older_than(root.path(), cutoff)
            .unwrap()
            .bytes(),
        8
    );
    assert_eq!(measure_dir_bytes(root.path(), 100).bytes(), 4);
    assert!(!stale_in_old.exists());
    assert!(!stale_in_mixed.exists());
    assert!(!old_dir.exists());
    assert!(fresh_in_mixed.is_file());
    assert!(mixed_dir.is_dir());
}

#[test]
fn vanished_entries_reclaim_nothing() {
    let root = tempfile::tempdir().unwrap();
    let mut outcome = CleanOutcome::default();
    clean_entry(
        &root.path().join("missing"),
        SystemTime::UNIX_EPOCH,
        &mut outcome,
    );
    assert_eq!(outcome.finish().unwrap().bytes(), 0);
}

#[test]
fn total_removal_failure_returns_error() {
    let root = tempfile::tempdir().unwrap();
    let sub = root.path().join("locked");
    fs::create_dir(&sub).unwrap();
    let file = sub.join("blocked.tmp");
    fs::write(&file, b"lock").unwrap();
    set_age(&file, 48 * 3600);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let lock = File::options()
            .read(true)
            .share_mode(0)
            .open(&file)
            .unwrap();
        assert!(clean_temp_dir(root.path()).is_err());
        drop(lock);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sub, fs::Permissions::from_mode(0o555)).unwrap();
        drop(clean_temp_dir(root.path()));
        fs::set_permissions(&sub, fs::Permissions::from_mode(0o755)).expect("restore");
    }
}

#[test]
fn temp_scans_are_bounded_and_do_not_follow_links() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let precious = outside.path().join("keep");
    fs::write(&precious, b"preserve").unwrap();
    let link = root.path().join("linked");
    crate::test_support::make_dir_link(outside.path(), &link).unwrap();
    assert_eq!(measure_dir_bytes(&link, 10).bytes(), 0);
    assert!(clean_temp_dir_older_than(&link, SystemTime::now()).is_err());
    assert_eq!(measure_dir_bytes(&precious, 10).bytes(), 0);
    assert_eq!(measure_dir_bytes(root.path(), 0).bytes(), 0);
    assert_eq!(measure_dir_bytes(root.path(), 10).bytes(), 0);
    assert_eq!(clean_temp_dir(root.path()).unwrap().bytes(), 0);
    assert!(link.exists());
    assert_eq!(fs::read(precious).unwrap(), b"preserve");
}

#[test]
fn the_first_failure_is_reported_when_nothing_was_removed() {
    let root = tempfile::tempdir().unwrap();
    let mut outcome = CleanOutcome::default();
    let missing = root.path().join("missing");
    clean_subdir(&missing, EntryAge::Stale, SystemTime::now(), &mut outcome);
    outcome.record_error(io::ErrorKind::PermissionDenied.into());
    assert_eq!(
        outcome.finish().unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
}

#[test]
fn a_stale_directory_that_cannot_be_removed_is_reported() {
    let root = tempfile::tempdir().unwrap();
    let busy = root.path().join("busy");
    fs::create_dir(&busy).unwrap();
    #[cfg(windows)]
    let (_open, target) = {
        use std::os::windows::fs::OpenOptionsExt;
        // Sharing reads but not deletes lets the scan list the directory and blocks its removal.
        let mut options = File::options();
        options.read(true).share_mode(1).custom_flags(0x0200_0000);
        (options.open(&busy).unwrap(), busy.clone())
    };
    // POSIX refuses to remove a directory through its own `.` entry.
    #[cfg(unix)]
    let target = busy.join(".");
    let mut outcome = CleanOutcome::default();
    clean_subdir(&target, EntryAge::Stale, SystemTime::now(), &mut outcome);
    assert!(outcome.finish().is_err());
    assert!(busy.is_dir());

    let mut missing_outcome = CleanOutcome::default();
    remove_temp_file(&root.path().join("missing.tmp"), 5, &mut missing_outcome);
    assert!(missing_outcome.finish().is_err());
}
