//! Purpose: Unit tests for bounded streaming `top_k` selection, heap eviction, and tie-breaking.

use super::*;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

fn fake_file(relative: &str, size: u64, modified: Option<SystemTime>) -> CollectedFile {
    CollectedFile {
        path: PathBuf::from(relative),
        relative: relative.to_owned(),
        name: relative.to_owned(),
        size,
        modified,
    }
}

#[test]
fn item_equality_compares_key_and_relative_path() {
    let t1 = SystemTime::UNIX_EPOCH + Duration::from_secs(10);
    let t2 = SystemTime::UNIX_EPOCH + Duration::from_secs(20);
    assert!(LargestItem(fake_file("a", 5, None)) == LargestItem(fake_file("a", 5, None)));
    assert!(LargestItem(fake_file("a", 5, None)) != LargestItem(fake_file("b", 5, None)));
    assert!(
        RecentItem {
            modified: t1,
            file: fake_file("a", 1, Some(t1)),
        } == RecentItem {
            modified: t1,
            file: fake_file("a", 2, Some(t1)),
        }
    );
    assert!(
        RecentItem {
            modified: t1,
            file: fake_file("a", 1, Some(t1)),
        } != RecentItem {
            modified: t2,
            file: fake_file("a", 1, Some(t2)),
        }
    );
}

#[test]
fn stream_largest_handles_zero_limit_and_heap_eviction() {
    let dir = tempfile::tempdir().unwrap();
    for (name, len) in [("a", 10), ("b", 500), ("c", 50), ("d", 1000), ("e", 200)] {
        fs::write(dir.path().join(name), "x".repeat(len)).unwrap();
    }
    let zero = stream_largest(dir.path(), 0, 1);
    assert!(zero.files.is_empty() && zero.considered == 5);
    let top2 = stream_largest(dir.path(), 2, 1);
    let names: Vec<_> = top2.files.iter().map(|f| f.relative.as_str()).collect();
    assert_eq!(names, ["d", "b"]);
}

#[test]
fn stream_recent_handles_zero_limit_ties_and_non_eviction() {
    let dir = tempfile::tempdir().unwrap();
    let now = SystemTime::now();
    let specs = [
        ("a_old", 400),
        ("oldest", 300),
        ("tie_a", 100),
        ("tie_b", 100),
        ("middle", 200),
        ("newest", 10),
        ("z_old", 450),
    ];
    for (name, age_secs) in specs {
        let p = dir.path().join(name);
        fs::File::create(&p)
            .unwrap()
            .set_modified(now - Duration::from_secs(age_secs))
            .unwrap();
    }
    assert!(stream_recent(dir.path(), now - Duration::from_secs(500), 0)
        .0
        .is_empty());
    let (top3, _) = stream_recent(dir.path(), now - Duration::from_secs(500), 3);
    let names: Vec<_> = top3.iter().map(|(_, f)| f.relative.as_str()).collect();
    assert_eq!(names, ["newest", "tie_a", "tie_b"]);
}

#[test]
fn recent_entries_skips_files_without_modification_time() {
    assert!(recent_item(fake_file("no_mtime", 10, None), SystemTime::UNIX_EPOCH).is_none());
}
