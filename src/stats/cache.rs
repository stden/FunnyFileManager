//! Purpose: Short-lived directory statistics cache.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use super::DirectoryStats;

/// How long an unchanged directory's statistics are reused across repeated
/// `Ctrl+L`, `F3`, and quick-view inspections.
const STATS_CACHE_TTL: Duration = Duration::from_secs(30);

/// Folders whose statistics are kept; past it the oldest answer makes room.
const MAX_CACHED_DIRS: usize = 256;

#[derive(Clone)]
pub(super) struct CachedStats {
    pub(super) modified: Option<SystemTime>,
    pub(super) checked_at: Instant,
    pub(super) stats: DirectoryStats,
}

pub(super) fn stats_cache() -> &'static Mutex<HashMap<PathBuf, CachedStats>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, CachedStats>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(super) fn lookup(
    directory: &Path,
    modified: Option<SystemTime>,
    now: Instant,
) -> Option<DirectoryStats> {
    stats_cache()
        .lock()
        .ok()
        .and_then(|guard| guard.get(directory).cloned())
        .filter(|entry| {
            entry.modified == modified
                && now.saturating_duration_since(entry.checked_at) < STATS_CACHE_TTL
        })
        .map(|entry| entry.stats)
}

pub(super) fn store(
    cache: &Mutex<HashMap<PathBuf, CachedStats>>,
    directory: PathBuf,
    entry: CachedStats,
) {
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= MAX_CACHED_DIRS && !guard.contains_key(&directory) {
            remove_oldest(&mut guard);
        }
        guard.insert(directory, entry);
    }
}

fn remove_oldest(cache: &mut HashMap<PathBuf, CachedStats>) {
    let oldest = cache
        .iter()
        .min_by_key(|(_, entry)| entry.checked_at)
        .map(|(directory, _)| directory.clone());
    cache.retain(|directory, _| Some(directory) != oldest.as_ref());
}

#[cfg(test)]
mod tests;
