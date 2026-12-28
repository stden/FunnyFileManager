//! Negative: a leak, a shared pointer cloned like a value, an empty destructor,
//! and an allocation spelled like a conversion.

use std::path::PathBuf;
use std::rc::Rc;

/// Holds nothing to release.
pub struct Guard;

/// Empty struct with redundant braces.
pub struct Empty {}

impl Drop for Guard {
    fn drop(&mut self) {}
}

/// Never frees the copy.
pub fn leak(text: &str) {
    std::mem::forget(text.to_owned());
}

/// Hides that only a pointer is copied.
#[must_use]
pub fn share(shared: &Rc<u8>) -> Rc<u8> {
    shared.clone()
}

/// Reads like a formatting step.
#[must_use]
pub fn owned() -> String {
    "name".to_string()
}

/// Allocates a temporary `String` just to push formatted text.
#[must_use]
pub fn append_num(n: u8) -> String {
    let mut out = String::new();
    out.push_str(&format!("{n}"));
    out
}

/// Separates initialization from the first segment push.
#[must_use]
pub fn child_path() -> PathBuf {
    let mut path = PathBuf::new();
    path.push("child");
    path
}

/// Linear scan over a string literal's chars rather than `contains`.
#[must_use]
pub fn has_digit(ch: char) -> bool {
    "0123456789".chars().any(|c| c == ch)
}

/// Maps a closure that ignores its index over a range.
#[must_use]
pub fn zeroes(count: usize) -> Vec<u8> {
    (0..count).map(|_| 0).collect()
}

/// Non-`Copy` tag used to prove `cloned_ref_to_slice_refs`.
#[derive(Clone)]
pub struct Tag;

const fn slice_len(items: &[Tag]) -> usize {
    items.len()
}

/// Clones a reference into a one-element slice instead of `std::slice::from_ref`.
#[must_use]
pub fn single_slice_len(item: &Tag) -> usize {
    slice_len(&[item.clone()])
}

/// Coordinate pair for checking grouping logic.
pub struct Pair {
    /// Horizontal coordinate.
    pub x: u32,
    /// Vertical coordinate.
    pub y: u32,
}

/// Compares mismatched fields in a compound boolean expression.
#[must_use]
pub const fn bad_group(a: &Pair, b: &Pair) -> bool {
    a.x < b.x && a.y < b.x && a.x < b.y
}

/// Mixes bitwise AND with bit shift without parentheses.
#[must_use]
pub const fn masked(a: u32, b: u32) -> u32 {
    a & b << 1
}
