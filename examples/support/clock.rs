//! Pin the menu bar and viewer clock, so a screenshot changes only when the interface does.

use ratatui::buffer::Buffer;

const PINNED: &str = "12:00 PM";

/// Replace a `h:MM AM` or `h:MM PM` reading on the top row with `12:00 PM`.
pub fn pin(buffer: &mut Buffer) {
    let top = buffer.area.y;
    for start in buffer.area.left()..buffer.area.right().saturating_sub(7) {
        let reading: String = (start..start + 8)
            .map(|column| buffer[(column, top)].symbol())
            .collect();
        if !is_reading(reading.as_bytes()) {
            continue;
        }
        for (column, digit) in (start..).zip(PINNED.chars()) {
            buffer[(column, top)].set_char(digit);
        }
    }
}

fn is_reading(text: &[u8]) -> bool {
    matches!(
        text,
        [
            b' ' | b'1',
            b'0'..=b'9',
            b':',
            b'0'..=b'5',
            b'0'..=b'9',
            b' ',
            b'A' | b'P',
            b'M'
        ]
    )
}
