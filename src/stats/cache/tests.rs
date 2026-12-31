//! Purpose: The statistics cache stays bounded however many folders are measured.

use super::*;

/// More folders than one session's inspections can still be reusing.
const VISITED: usize = 2_000;
const LIMIT: usize = 256;

#[test]
fn measuring_many_folders_does_not_grow_the_cache_without_limit() {
    let cache = Mutex::new(HashMap::new());
    let started = Instant::now();
    // The last folder is measured twice: refreshing it needs no room.
    for index in (0..VISITED).chain([VISITED - 1]) {
        let age = Duration::from_millis(u64::try_from(index).unwrap());
        store(
            &cache,
            PathBuf::from(format!("/folder-{index}")),
            CachedStats {
                modified: None,
                checked_at: started + age,
                stats: DirectoryStats::default(),
            },
        );
    }

    let cache = cache.into_inner().unwrap();
    assert_eq!(cache.len(), LIMIT, "cached folders");
    let kept = |index: usize| cache.contains_key(Path::new(&format!("/folder-{index}")));
    assert!(!kept(VISITED - LIMIT - 1), "the oldest folders go");
    assert!(kept(VISITED - LIMIT) && kept(VISITED - 1));
}
