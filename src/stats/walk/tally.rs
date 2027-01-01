//! Purpose: Running per-subtree tally used by `walk`.

use super::super::{ContentKind, KindTotal, LargeFile, Shape, LARGEST_SHOWN};
use super::ChildSize;
use crate::values::entry::FileSize;

/// One subtree's contribution, before it is folded into the parent's totals.
#[derive(Default)]
pub(in crate::stats) struct Tally {
    pub(super) size: u64,
    pub(super) files: usize,
    pub(super) directories: usize,
    /// Folders the walk could not list.
    pub(in crate::stats) unread: usize,
    /// Entries named `.git`, files or folders, seen anywhere below.
    pub(in crate::stats) git_entries: usize,
    by_kind: [(u64, usize); ContentKind::COUNT],
    pub(super) largest: Vec<LargeFile>,
}

impl Tally {
    /// Bytes under the subtree walked so far.
    pub(in crate::stats) const fn bytes(&self) -> u64 {
        self.size
    }

    pub(in crate::stats) fn absorb(&mut self, other: Self) {
        self.size += other.size;
        self.files += other.files;
        self.directories += other.directories;
        self.unread += other.unread;
        self.git_entries += other.git_entries;
        for (dst, (size, files)) in self.by_kind.iter_mut().zip(other.by_kind) {
            dst.0 += size;
            dst.1 += files;
        }
        self.largest.extend(other.largest);
        keep_largest(&mut self.largest);
    }

    pub(super) const fn child(&self, name: String) -> ChildSize {
        ChildSize {
            name,
            size: FileSize::from_bytes(self.size),
            files: self.files,
        }
    }

    pub(in crate::stats) fn record_leaf(
        &mut self,
        name: &str,
        pfx: Option<&str>,
        (shape, size): (Shape, u64),
    ) {
        if shape == Shape::File {
            record_file(self, name, pfx, size);
        } else if shape == Shape::Special {
            self.files += 1;
        }
    }

    /// Another name of a file already sized: a file of its kind, with no
    /// bytes of its own.
    #[cfg(unix)]
    pub(super) fn record_another_name(&mut self, name: &str) {
        self.files += 1;
        add_kind_tally(&mut self.by_kind, ContentKind::of(name).index(), 0);
    }
}

pub(super) fn keep_largest(files: &mut Vec<LargeFile>) {
    files.sort_by_key(|file| std::cmp::Reverse(file.size));
    files.truncate(LARGEST_SHOWN);
}

pub(super) fn kind_totals(total: &Tally) -> Vec<KindTotal> {
    let mut by_kind: Vec<KindTotal> = ContentKind::ALL
        .into_iter()
        .zip(total.by_kind)
        .filter(|(_, (_, files))| *files > 0)
        .map(|(kind, (size, files))| KindTotal {
            kind,
            size: FileSize::from_bytes(size),
            files,
        })
        .collect();
    by_kind.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.kind.cmp(&b.kind)));
    by_kind
}

fn record_file(tally: &mut Tally, name: &str, prefix: Option<&str>, size: u64) {
    tally.size += size;
    tally.files += 1;
    add_kind_tally(&mut tally.by_kind, ContentKind::of(name).index(), size);
    let size = FileSize::from_bytes(size);
    if tally.largest.len() < LARGEST_SHOWN || tally.largest.last().is_none_or(|f| size > f.size) {
        let path = prefix.map_or_else(|| name.to_owned(), |dir| format!("{dir}/{name}"));
        tally.largest.push(LargeFile { path, size });
        keep_largest(&mut tally.largest);
    }
}

pub(in crate::stats) fn add_kind_tally(slots: &mut [(u64, usize)], index: usize, size: u64) {
    if let Some(slot) = slots.get_mut(index) {
        slot.0 += size;
        slot.1 += 1;
    }
}
