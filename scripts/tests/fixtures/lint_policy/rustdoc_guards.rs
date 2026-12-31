//! Negative: doc comments that `rustdoc::all` must reject.

/// See [Missing], https://example.com, <b>unclosed, and `dangling.
#[must_use]
pub const fn bad_docs() -> u8 {
    1
}
