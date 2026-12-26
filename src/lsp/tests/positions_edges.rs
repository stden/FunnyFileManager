//! Purpose: Boundary and overflow checks for LSP UTF-16 position conversions.

use super::super::positions::*;

#[test]
fn byte_range_returns_none_when_either_endpoint_is_invalid() {
    let invalid = Position {
        line: 5,
        character: 0,
    };
    let ok = Position {
        line: 0,
        character: 1,
    };
    assert_eq!(
        byte_range(
            "abc",
            Range {
                start: invalid,
                end: ok
            }
        ),
        None
    );
    assert_eq!(
        byte_range(
            "abc",
            Range {
                start: ok,
                end: invalid
            }
        ),
        None
    );
}

#[test]
fn from_chars_and_to_chars_reject_u32_overflows() {
    if usize::BITS > 32 {
        assert_eq!(from_chars(usize::MAX, "a", 0), None);
        assert_eq!(from_chars(0, "a", usize::MAX), None);
        assert_eq!(from_chars(usize::MAX, "é", 0), None);
        assert_eq!(to_chars("é", u32::MAX), None);
    }
}
