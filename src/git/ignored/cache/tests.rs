//! Unit tests: stamp-validated ignore cache — lookup, store, and invalidation.

use super::{
    insert, invalidate_under, lookup, remove_oldest, store, CachedIgnored, IgnoreStamp,
    MAX_CACHED_DIRS,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tempfile::TempDir;

fn zero_stamp() -> IgnoreStamp {
    IgnoreStamp {
        index_stamp: None,
        rules_hash: 0,
        entries_hash: 0,
    }
}

fn stamp(rules: u64, entries: u64) -> IgnoreStamp {
    IgnoreStamp {
        index_stamp: None,
        rules_hash: rules,
        entries_hash: entries,
    }
}

#[test]
fn lookup_returns_none_for_unknown_directory() {
    let dir = TempDir::new().expect("temp");
    assert!(lookup(dir.path(), zero_stamp()).is_none());
}

#[test]
fn store_then_lookup_with_matching_stamp_returns_the_list() {
    let dir = TempDir::new().expect("temp");
    let s = stamp(1, 2);
    let ignored = vec!["target".to_owned(), ".cache".to_owned()];
    store(dir.path(), s, &ignored);
    assert_eq!(lookup(dir.path(), s), Some(ignored));
}

#[test]
fn lookup_returns_none_when_stamp_differs() {
    let dir = TempDir::new().expect("temp");
    store(dir.path(), stamp(10, 20), &["a".to_owned()]);
    // Different rules_hash — cache miss.
    assert!(lookup(dir.path(), stamp(99, 20)).is_none());
}

#[test]
fn invalidate_under_clears_subdirectory_entries() {
    let repo = TempDir::new().expect("temp");
    let sub = repo.path().join("sub");
    let s = stamp(3, 4);
    store(&sub, s, &["out".to_owned()]);
    assert!(
        lookup(&sub, s).is_some(),
        "must be cached before invalidation"
    );
    invalidate_under(repo.path());
    assert!(
        lookup(&sub, s).is_none(),
        "must be evicted after invalidation"
    );
}

#[test]
fn invalidate_under_keeps_unrelated_entries() {
    let repo_a = TempDir::new().expect("temp");
    let repo_b = TempDir::new().expect("temp");
    let s = stamp(5, 6);
    store(repo_a.path(), s, &["dist".to_owned()]);
    store(repo_b.path(), s, &["out".to_owned()]);
    invalidate_under(repo_a.path());
    // repo_b is unrelated; it should still be cached.
    assert!(lookup(repo_b.path(), s).is_some());
}

#[test]
fn capture_entries_hash_is_order_independent_and_tracks_entry_kind() {
    let dir = TempDir::new().expect("temp");
    let forward = IgnoreStamp::capture(
        dir.path(),
        dir.path(),
        dir.path(),
        &[("a.log", false), ("target", true)],
    );
    let reverse = IgnoreStamp::capture(
        dir.path(),
        dir.path(),
        dir.path(),
        &[("target", true), ("a.log", false)],
    );
    let file_instead_of_dir = IgnoreStamp::capture(
        dir.path(),
        dir.path(),
        dir.path(),
        &[("a.log", false), ("target", false)],
    );
    assert!(forward == reverse);
    assert!(forward != file_instead_of_dir);
}

fn cached_at(checked_at: Instant) -> CachedIgnored {
    CachedIgnored {
        stamp: zero_stamp(),
        checked_at,
        ignored: Vec::new(),
    }
}

#[test]
fn ignore_cache_evicts_oldest_directory_at_capacity() {
    // Filling the process-wide cache would evict other tests' warm entries.
    let mut cache = HashMap::new();
    let oldest = Path::new("oldest");
    let newest = Path::new("newest");
    let now = Instant::now();
    let later = now + Duration::from_secs(1);
    insert(&mut cache, oldest, cached_at(now));
    for i in 1..MAX_CACHED_DIRS {
        let directory = PathBuf::from(format!("d{i}"));
        insert(&mut cache, &directory, cached_at(later));
    }
    assert_eq!(cache.len(), MAX_CACHED_DIRS);
    assert!(cache.contains_key(oldest));

    insert(&mut cache, newest, cached_at(later));
    assert_eq!(cache.len(), MAX_CACHED_DIRS);
    assert!(!cache.contains_key(oldest));
    assert!(cache.contains_key(newest));
}

#[test]
fn remove_oldest_handles_empty_and_nonempty_maps() {
    let mut map = HashMap::new();
    remove_oldest(&mut map);
    assert!(map.is_empty());

    let older = PathBuf::from("older");
    let newer = PathBuf::from("newer");
    let now = Instant::now();
    map.insert(older.clone(), cached_at(now));
    map.insert(newer.clone(), cached_at(now + Duration::from_secs(1)));
    remove_oldest(&mut map);
    assert!(!map.contains_key(&older));
    assert!(map.contains_key(&newer));
}
