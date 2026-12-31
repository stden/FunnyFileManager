//! Purpose: Invalidation must prevent older probes from restoring stale answers.

use super::*;
use tempfile::TempDir;

#[test]
fn invalidating_a_folder_without_a_repository_keeps_the_cache_empty() {
    let root = TempDir::new().unwrap();

    invalidate_repo_cache_for(root.path());

    assert!(!repo_cache().lock().unwrap().contains_key(root.path()));
}

#[test]
fn invalidation_rejects_a_probe_started_before_it() {
    let repo = TempDir::new().expect("repository");
    let git_dir = repo.path().join(".git");
    fs::create_dir(&git_dir).expect("git directory");
    let stamp = RepoStamp::capture(repo.path(), &git_dir);
    let started = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .expect("clock has a prior instant");

    invalidate_repo_cache_for(repo.path());
    store_cached(repo.path().to_path_buf(), stamp, started, true);

    assert_eq!(fast_or_cached(repo.path(), stamp, Instant::now()), None);
}

#[test]
fn older_probe_cannot_replace_a_newer_answer_after_invalidation() {
    let repo = TempDir::new().expect("repository");
    let git_dir = repo.path().join(".git");
    fs::create_dir(&git_dir).expect("git directory");
    let stamp = RepoStamp::capture(repo.path(), &git_dir);
    let started = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .expect("clock has a prior instant");

    invalidate_repo_cache_for(repo.path());
    store_cached(repo.path().to_path_buf(), stamp, Instant::now(), false);
    store_cached(repo.path().to_path_buf(), stamp, started, true);

    assert_eq!(
        fast_or_cached(repo.path(), stamp, Instant::now()),
        Some(false)
    );
    assert!(!query_dirty(
        &repo.path().join("missing-worktree"),
        &git_dir
    ));
}

#[cfg(unix)]
#[test]
fn non_regular_git_entry_is_ignored_without_blocking() {
    let dir = TempDir::new().expect("temp dir");
    crate::test_support::make_fifo(&dir.path().join(".git")).expect("fifo");
    assert_eq!(repo_git_dir(dir.path()), None);
}

#[test]
fn visiting_many_repositories_does_not_grow_the_cache_without_limit() {
    const VISITED: usize = 10_000;
    const LIMIT: usize = 4_096;
    let stamp = RepoStamp::capture(Path::new("/none"), Path::new("/none"));
    let mut cache = HashMap::new();
    let started = Instant::now();
    for index in 0..VISITED {
        let age = Duration::from_millis(u64::try_from(index).unwrap());
        let checked_at = started + age;
        let slot = if index % 2 == 0 {
            CacheSlot::Invalidated(checked_at)
        } else {
            CacheSlot::Answer(CachedRepo {
                stamp,
                checked_at,
                dirty: false,
            })
        };
        remember(&mut cache, PathBuf::from(format!("/repo-{index}")), slot);
    }
    // Refreshing a remembered repository needs no room.
    let newest = PathBuf::from(format!("/repo-{}", VISITED - 1));
    remember(&mut cache, newest, CacheSlot::Invalidated(started));

    assert_eq!(cache.len(), LIMIT, "cached repositories");
    let kept = |index: usize| cache.contains_key(Path::new(&format!("/repo-{index}")));
    assert!(!kept(VISITED - LIMIT - 1), "the oldest repositories go");
    assert!(kept(VISITED - LIMIT) && kept(VISITED - 1));
}
