//! Purpose: Name the source of a server-side copy.

/// The `x-amz-copy-source` value, percent-encoded as S3 requires: the SDK sends
/// the header as given.
pub(super) fn copy_source(bucket: &str, key: &str) -> String {
    let mut source = format!("{bucket}/");
    for byte in key.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~/".contains(&byte) {
            source.push(char::from(byte));
        } else {
            let hex = |nibble: u8| {
                char::from_digit(u32::from(nibble), 16).map_or('0', |c| c.to_ascii_uppercase())
            };
            source.extend(['%', hex(byte >> 4), hex(byte & 0x0f)]);
        }
    }
    source
}

pub(super) fn valid_copy_source(bucket: &str, key: &str) -> bool {
    !bucket.is_empty()
        && !key.is_empty()
        && !bucket
            .chars()
            .any(|c| c.is_control() || matches!(c, '?' | '#' | '/' | '%'))
        && !key.chars().any(char::is_control)
}
