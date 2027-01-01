//! Purpose: Colour values of a theme and what the terminal can show of them.

use std::ffi::OsString;

use ratatui::style::Color;

const NAMES: [(&str, Color); 17] = [
    ("black", Color::Black),
    ("red", Color::Red),
    ("green", Color::Green),
    ("yellow", Color::Yellow),
    ("blue", Color::Blue),
    ("magenta", Color::Magenta),
    ("cyan", Color::Cyan),
    ("gray", Color::Gray),
    ("dark-gray", Color::DarkGray),
    ("light-red", Color::LightRed),
    ("light-green", Color::LightGreen),
    ("light-yellow", Color::LightYellow),
    ("light-blue", Color::LightBlue),
    ("light-magenta", Color::LightMagenta),
    ("light-cyan", Color::LightCyan),
    ("white", Color::White),
    ("default", Color::Reset),
];

/// Intensities of the 6×6×6 cube, palette entries 16 to 231.
const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// A colour as a theme file writes it: a name, a palette index or `#rrggbb`.
#[must_use]
pub fn parse(text: &str) -> Option<Color> {
    if let Some(hex) = text.strip_prefix('#') {
        return parse_hex(hex);
    }
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        return text.parse().ok().map(Color::Indexed);
    }
    NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(text))
        .map(|(_, color)| *color)
}

fn parse_hex(hex: &str) -> Option<Color> {
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some(Color::Rgb(red, green, blue))
}

/// The nearest of the cube and grey ramp entries for an RGB colour. The first
/// sixteen entries are skipped: their values are the terminal's choice.
#[must_use]
pub fn to_256(color: Color) -> Color {
    let Color::Rgb(red, green, blue) = color else {
        return color;
    };
    let target = [red, green, blue];
    let cube = (16..=231_u8).map(|index| {
        let offset = index - 16;
        let level = |step: u8| CUBE.get(usize::from(step % 6)).copied().unwrap_or(0);
        (
            index,
            [level(offset / 36), level(offset / 6), level(offset)],
        )
    });
    let ramp = (232..=255_u8).map(|index| (index, [8 + (index - 232) * 10; 3]));
    cube.chain(ramp)
        .min_by_key(|(_, candidate)| distance(*candidate, target))
        .map_or(color, |(index, _)| Color::Indexed(index))
}

fn distance(left: [u8; 3], right: [u8; 3]) -> u32 {
    left.iter()
        .zip(right)
        .map(|(a, b)| u32::from(a.abs_diff(b)).pow(2))
        .sum()
}

/// What the terminal's environment says about colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Display {
    pub no_color: bool,
    pub truecolor: bool,
}

impl Default for Display {
    fn default() -> Self {
        Self {
            no_color: false,
            truecolor: true,
        }
    }
}

impl Display {
    /// `NO_COLOR` counts when non-empty, the rule crossterm applies.
    pub fn detect(variable: impl Fn(&str) -> Option<OsString>) -> Self {
        let colorterm = variable("COLORTERM").map(|value| value.to_ascii_lowercase());
        Self {
            no_color: variable("NO_COLOR").is_some_and(|value| !value.is_empty()),
            truecolor: colorterm.is_some_and(|value| value == "truecolor" || value == "24bit"),
        }
    }
}

#[cfg(test)]
mod tests;
