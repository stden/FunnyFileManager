//! Purpose: Size-descending duplicate-content grouping with edge-sample pre-filtering.

use crate::checksum::{edge_fingerprint, EDGE_THRESHOLD_BYTES};
use crate::walk::Gaps;
use crate::{checksum_of, format_size, saturating_u64, CollectedFile};
use serde_json::json;
use std::collections::{btree_map::Entry, BTreeMap};
#[cfg(unix)]
use std::fs;
use std::path::Path;

pub(super) fn duplicate_groups(
    files: &[CollectedFile],
    min_size: u64,
    gaps: &mut Gaps,
) -> (Vec<serde_json::Value>, u64) {
    duplicate_groups_with(files, min_size, gaps, identity)
}

pub(super) fn duplicate_groups_with(
    files: &[CollectedFile],
    min_size: u64,
    gaps: &mut Gaps,
    identity: fn(&Path) -> Option<(u64, u64)>,
) -> (Vec<serde_json::Value>, u64) {
    let mut by_size: BTreeMap<u64, Vec<&CollectedFile>> = BTreeMap::new();
    for file in files.iter().filter(|file| file.size >= min_size) {
        by_size.entry(file.size).or_default().push(file);
    }

    let mut groups = Vec::new();
    let mut wasted = 0u64;
    let mut links = HardLinks::new();
    for (&size, names) in by_size.iter().rev().filter(|(_, group)| group.len() > 1) {
        let candidates = &distinct_files(names, &mut links, identity);
        if candidates.len() < 2 {
            continue;
        }
        if size > EDGE_THRESHOLD_BYTES {
            record_large_duplicates(size, candidates, &mut groups, &mut wasted, gaps);
        } else {
            record_hashed_duplicates(size, candidates, &mut groups, &mut wasted, gaps);
        }
    }
    note_hard_links(&mut groups, &links);
    (groups, wasted)
}

/// Further names of a file, under the name that stands for it.
pub(super) type HardLinks<'a> = BTreeMap<&'a str, Vec<&'a str>>;

/// One entry per file rather than per name: hard links are one file, and
/// removing one of its names frees nothing.
pub(super) fn distinct_files<'a>(
    names: &[&'a CollectedFile],
    links: &mut HardLinks<'a>,
    identity: fn(&Path) -> Option<(u64, u64)>,
) -> Vec<&'a CollectedFile> {
    let mut sorted = names.to_vec();
    sorted.sort_by(|left, right| left.relative.cmp(&right.relative));
    let mut seen = BTreeMap::new();
    let mut distinct = Vec::new();
    for file in sorted {
        let Some(identity) = identity(&file.path) else {
            distinct.push(file);
            continue;
        };
        match seen.entry(identity) {
            Entry::Vacant(slot) => {
                slot.insert(file.relative.as_str());
                distinct.push(file);
            }
            Entry::Occupied(first) => links.entry(*first.get()).or_default().push(&file.relative),
        }
    }
    distinct
}

/// Device and inode, where the platform exposes them through `std`.
#[cfg(unix)]
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::symlink_metadata(path).ok()?;
    Some((meta.dev(), meta.ino()))
}

#[cfg(not(unix))]
fn identity(_path: &Path) -> Option<(u64, u64)> {
    None
}

pub(super) fn note_hard_links(groups: &mut [serde_json::Value], links: &HardLinks<'_>) {
    for group in groups {
        let named: serde_json::Map<_, _> = group["paths"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .filter_map(|path| Some((path.to_owned(), json!(links.get(path)?))))
            .collect();
        if !named.is_empty() {
            group["hard_links"] = named.into();
        }
    }
}

fn record_large_duplicates(
    size: u64,
    candidates: &[&CollectedFile],
    groups: &mut Vec<serde_json::Value>,
    wasted: &mut u64,
    gaps: &mut Gaps,
) {
    let mut by_edge: BTreeMap<[u8; 32], Vec<&CollectedFile>> = BTreeMap::new();
    for &file in candidates {
        if let Some(edge) = edge_fingerprint(&file.path, size) {
            by_edge.entry(edge).or_default().push(file);
        } else {
            gaps.skip();
        }
    }
    for subgroup in by_edge.into_values().filter(|sub| sub.len() > 1) {
        record_hashed_duplicates(size, &subgroup, groups, wasted, gaps);
    }
}

fn record_hashed_duplicates(
    size: u64,
    candidates: &[&CollectedFile],
    groups: &mut Vec<serde_json::Value>,
    wasted: &mut u64,
    gaps: &mut Gaps,
) {
    let mut by_hash: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for file in candidates {
        if let Some(hash) = checksum_of(&file.path) {
            by_hash.entry(hash).or_default().push(&file.relative);
        } else {
            gaps.skip();
        }
    }
    for (hash, paths) in by_hash.into_iter().filter(|(_, paths)| paths.len() > 1) {
        *wasted += size * (saturating_u64(paths.len()) - 1);
        groups.push(json!({
            "checksum": hash, "size": size, "size_human": format_size(size),
            "copies": paths.len(), "paths": paths,
        }));
    }
}
