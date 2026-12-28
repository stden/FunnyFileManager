//! Purpose: Domain newtypes and policy enums for the file viewer and >10 MB windowing.

use std::num::NonZeroUsize;

/// Zero-based line index within decoded text or formatted hex output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct LineNumber(usize);

impl LineNumber {
    pub(super) const ZERO: Self = Self(0);

    pub(super) const fn new(line: usize) -> Self {
        Self(line)
    }

    pub(super) const fn get(self) -> usize {
        self.0
    }

    pub(super) const fn saturating_add(self, lines: usize) -> Self {
        Self(self.0.saturating_add(lines))
    }

    pub(super) const fn saturating_sub(self, lines: usize) -> Self {
        Self(self.0.saturating_sub(lines))
    }

    pub(super) const fn distance_from(self, earlier: Self) -> usize {
        self.0.saturating_sub(earlier.0)
    }

    pub(super) const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// Byte offset or byte length within a viewed file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ByteOffset(u64);

impl ByteOffset {
    pub(super) const ZERO: Self = Self(0);

    pub(super) const fn new(bytes: u64) -> Self {
        Self(bytes)
    }

    pub(super) const fn get(self) -> u64 {
        self.0
    }

    pub(super) const fn saturating_add(self, bytes: u64) -> Self {
        Self(self.0.saturating_add(bytes))
    }

    pub(super) const fn saturating_sub(self, bytes: u64) -> Self {
        Self(self.0.saturating_sub(bytes))
    }

    pub(super) const fn distance_from(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }

    pub(super) const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// Sparse index checkpoint pairing a line number with its starting byte offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LineCheckpoint {
    pub(super) line: LineNumber,
    pub(super) offset: ByteOffset,
}

impl LineCheckpoint {
    pub(super) const START: Self = Self {
        line: LineNumber::ZERO,
        offset: ByteOffset::ZERO,
    };
}

/// Half-open line range `[start, start + count)` requested from the backing store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LineWindow {
    pub(super) start: LineNumber,
    pub(super) count: usize,
}

impl LineWindow {
    pub(super) const fn new(start: LineNumber, count: usize) -> Self {
        Self { start, count }
    }

    pub(super) const fn end(self) -> LineNumber {
        self.start.saturating_add(self.count)
    }
}

/// Validated non-zero tab stop width for viewer tab expansion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TabWidth(NonZeroUsize);

impl TabWidth {
    pub(super) fn from_raw(tab_size: usize) -> Self {
        Self(NonZeroUsize::new(tab_size).unwrap_or(NonZeroUsize::MIN))
    }

    pub(super) const fn get(self) -> usize {
        self.0.get()
    }
}

/// Tab rendering policy for decoded text lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TabExpansion {
    Preserve,
    Expand(TabWidth),
}
