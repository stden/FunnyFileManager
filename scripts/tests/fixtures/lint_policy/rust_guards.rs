//! Negative: identifiers a later edition or a reader's font gets wrong, and import noise.

use std::cmp::{max};

/// `gen` is a keyword in edition 2024.
#[must_use]
pub fn gen(left: u8, right: u8) -> u8 {
    max(left, right)
}

/// Looks like `ETE` in some fonts and cannot be typed on others.
pub const ÉTÉ: u8 = 1;

/// Negates the result of `.abs()`, not `-1`.
#[must_use]
pub const fn ambiguous_neg() -> i32 {
    -1_i32.abs()
}

/// Omits an explicit ABI string (`extern "C"`).
pub type DefaultAbi = extern fn();

/// Non-`Clone` type whose `.clone()` call resolves to `&T::clone`.
pub struct NonClone;

/// Calls `.clone()` on a shared reference to a non-`Clone` value.
#[must_use]
pub fn noop_clone(value: &NonClone) -> &NonClone {
    value.clone()
}
