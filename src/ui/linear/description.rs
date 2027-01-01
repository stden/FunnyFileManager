//! Scan visual rows once, keeping only the portion of the description on screen.

use crate::ui::{printable_name, Cells};

/// Clamp End and stale scroll offsets after resize to the last visual row.
/// A normal page stops scanning as soon as the screen fills.
pub(super) fn viewport(
    mut text: &str,
    scroll: &mut usize,
    width: usize,
    height: usize,
) -> Vec<String> {
    let mut rows = Vec::new();
    if text.is_empty() {
        *scroll = 0;
    }
    let mut index = 0_usize;
    while !text.is_empty() && rows.len() < height {
        let (line, remaining) = split_row(text, width.max(2));
        if remaining.is_empty() {
            *scroll = index.min(*scroll);
        }
        if index >= *scroll {
            rows.push(printable_name(line).into_owned());
        }
        index += 1;
        text = remaining;
    }
    rows
}

/// Consume a hard break immediately following a full row, including CRLF.
/// Scanning by character avoids checking the entire remaining paragraph on
/// every soft break. A two-column minimum accommodates a wide first glyph.
fn split_row(text: &str, width: usize) -> (&str, &str) {
    let mut used = 0;
    for (index, ch) in text.char_indices() {
        if ch == '\n' || ch == '\r' {
            let rest = text.get(index..).unwrap_or_default();
            if let Some(tail) = rest
                .strip_prefix("\r\n")
                .or_else(|| rest.strip_prefix('\n'))
            {
                return (text.get(..index).unwrap_or_default(), tail);
            }
        }
        used += columns(ch);
        if used > width && index > 0 {
            return text.split_at_checked(index).unwrap_or((text, ""));
        }
    }
    (text, "")
}

fn columns(ch: char) -> usize {
    if ch.is_ascii() {
        // A control character is drawn as a one-column replacement.
        return 1;
    }
    let mut bytes = [0; 4];
    Cells::of(&printable_name(ch.encode_utf8(&mut bytes))).get()
}
