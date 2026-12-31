//! Purpose: Streaming bounded min-heap selectors for `largest_files` and `recent_files`.

use crate::walk::{walk_files_with_gaps, CollectedFile, Gaps, WALK_BUDGET};
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::path::Path;
use std::time::SystemTime;

#[cfg(test)]
mod tests;

pub(super) struct LargestSummary {
    pub files: Vec<CollectedFile>,
    pub considered: usize,
    pub total_bytes: u64,
    pub gaps: Gaps,
}

struct LargestItem(CollectedFile);

impl Eq for LargestItem {}

impl PartialEq for LargestItem {
    fn eq(&self, other: &Self) -> bool {
        self.0.size == other.0.size && self.0.relative == other.0.relative
    }
}

impl Ord for LargestItem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .size
            .cmp(&other.0.size)
            .then_with(|| other.0.relative.cmp(&self.0.relative))
    }
}

impl PartialOrd for LargestItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct RecentItem {
    modified: SystemTime,
    file: CollectedFile,
}

impl Eq for RecentItem {}

impl PartialEq for RecentItem {
    fn eq(&self, other: &Self) -> bool {
        self.modified == other.modified && self.file.relative == other.file.relative
    }
}

impl Ord for RecentItem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.modified
            .cmp(&other.modified)
            .then_with(|| other.file.relative.cmp(&self.file.relative))
    }
}

impl PartialOrd for RecentItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Stream `root` once, retaining at most `limit` largest entries >= `min_size`.
pub(super) fn stream_largest(root: &Path, limit: usize, min_size: u64) -> LargestSummary {
    let mut heap: BinaryHeap<Reverse<LargestItem>> = BinaryHeap::with_capacity(limit.min(1024));
    let mut considered = 0usize;
    let mut total_bytes = 0u64;

    let gaps = walk_files_with_gaps(root, root, WALK_BUDGET, &mut |file| {
        if file.size >= min_size {
            considered += 1;
            total_bytes += file.size;
            push_largest(&mut heap, file, limit);
        }
    });

    let mut files: Vec<CollectedFile> = heap.into_iter().map(|Reverse(entry)| entry.0).collect();
    files.sort_by(|a, b| {
        b.size
            .cmp(&a.size)
            .then_with(|| a.relative.cmp(&b.relative))
    });
    LargestSummary {
        files,
        considered,
        total_bytes,
        gaps,
    }
}

fn push_largest(heap: &mut BinaryHeap<Reverse<LargestItem>>, file: CollectedFile, limit: usize) {
    if limit == 0 {
        return;
    }
    let item = Reverse(LargestItem(file));
    if heap.len() < limit {
        heap.push(item);
    } else if heap.peek().is_some_and(|worst| item.0 > worst.0) {
        heap.pop();
        heap.push(item);
    }
}

fn recent_item(file: CollectedFile, cutoff: SystemTime) -> Option<RecentItem> {
    let modified = file.modified.filter(|&ts| ts >= cutoff)?;
    Some(RecentItem { modified, file })
}

/// Stream `root` once, retaining at most `limit` entries modified at or after `cutoff`.
pub(super) fn stream_recent(
    root: &Path,
    cutoff: SystemTime,
    limit: usize,
) -> (Vec<(SystemTime, CollectedFile)>, Gaps) {
    let mut heap: BinaryHeap<Reverse<RecentItem>> = BinaryHeap::with_capacity(limit.min(1024));
    let gaps = walk_files_with_gaps(root, root, WALK_BUDGET, &mut |file| {
        if limit == 0 {
            return;
        }
        let Some(recent) = recent_item(file, cutoff) else {
            return;
        };
        let item = Reverse(recent);
        if heap.len() < limit {
            heap.push(item);
        } else if heap.peek().is_some_and(|oldest| item.0 > oldest.0) {
            heap.pop();
            heap.push(item);
        }
    });

    let mut items: Vec<RecentItem> = heap.into_iter().map(|Reverse(entry)| entry).collect();
    items.sort_by(|left, right| {
        right
            .modified
            .cmp(&left.modified)
            .then_with(|| left.file.relative.cmp(&right.file.relative))
    });
    let files = items
        .into_iter()
        .map(|item| (item.modified, item.file))
        .collect();
    (files, gaps)
}
