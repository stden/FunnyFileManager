//! Purpose: Preview and opt-in pruning of old compiler cache entries.
use super::{project, CleanupOutcome};
use crate::models::{BuildCache, CleanupCandidate, CleanupKind};
use crate::ops::sccache;
use file_id::FileId;
use std::io::{self, Read};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// A tool-specific tag takes precedence over generic whole-cache removal.
pub(super) fn tool(path: &Path) -> Option<BuildCache> {
    #[cfg(unix)]
    if path
        .join(".rustc_info.json")
        .symlink_metadata()
        .is_ok_and(|m| project::regular_file(&m))
    {
        return Some(BuildCache::Cargo);
    }
    let marker = path.join("CACHEDIR.TAG");
    if !marker
        .symlink_metadata()
        .is_ok_and(|m| project::regular_file(&m))
    {
        return None;
    }
    let mut tag = String::new();
    project::open_tag(&marker)
        .ok()?
        .take(256)
        .read_to_string(&mut tag)
        .ok()?;
    if tag.contains("created by sccache.") {
        return Some(BuildCache::Sccache);
    }
    #[cfg(unix)]
    if tag.contains("created by cargo.") {
        return Some(BuildCache::Cargo);
    }
    None
}

fn cutoff(now: SystemTime, retention: Duration) -> io::Result<SystemTime> {
    now.checked_sub(retention)
        .ok_or_else(|| io::Error::other("Cannot determine build cache age"))
}

pub(super) fn measure(row: &mut CleanupCandidate, tool: BuildCache) -> io::Result<Option<u64>> {
    row.kind = CleanupKind::BuildCache {
        tool,
        preview: None,
    };
    let Some(id) = project::directory_id(&row.path) else {
        return Ok(None);
    };
    let cutoff = cutoff(SystemTime::now(), Duration::from_hours(24))?;
    let bytes = match tool {
        BuildCache::Sccache => sccache::scan(&row.path)?
            .objects
            .iter()
            .take_while(|object| object.last_used < cutoff)
            .map(|object| object.bytes)
            .sum(),
        #[cfg(unix)]
        BuildCache::Cargo => crate::ops::cargo_cache::prune(&row.path, cutoff, 0, false)?.1,
    };
    if bytes == 0 || !project::same_directory(&row.path, id) {
        return Ok(None);
    }
    row.kind = CleanupKind::BuildCache {
        tool,
        preview: Some((id, cutoff)),
    };
    Ok(Some(bytes))
}

pub(super) fn remove(
    path: &Path,
    tool: BuildCache,
    preview: Option<(FileId, SystemTime)>,
    outcome: &mut CleanupOutcome,
) -> io::Result<()> {
    let (id, cutoff) = preview
        .filter(|(id, _)| project::same_directory(path, *id))
        .ok_or_else(|| io::Error::other("Build cache changed since preview"))?;
    match tool {
        BuildCache::Sccache => {
            let cache = sccache::scan(path)?;
            project::require_directory(path, id)?;
            for object in cache.objects.iter().take_while(|o| o.last_used < cutoff) {
                outcome.record(cache.remove(object, cutoff));
            }
        }
        #[cfg(unix)]
        BuildCache::Cargo => {
            let (_, removed) = crate::ops::cargo_cache::prune(path, cutoff, 0, true)?;
            outcome.record(Ok(removed));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
