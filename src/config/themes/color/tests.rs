//! Theme colour values: parsing, the 256-colour fallback and terminal detection.

use super::*;

#[test]
fn names_indexes_and_hex_values_parse() {
    for (text, expected) in [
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
        ("Light-Cyan", Color::LightCyan),
        ("0", Color::Indexed(0)),
        ("255", Color::Indexed(255)),
        ("#1a2B3c", Color::Rgb(26, 43, 60)),
    ] {
        assert_eq!(parse(text), Some(expected), "{text}");
    }
}

#[test]
fn malformed_values_are_refused() {
    for text in [
        "", "256", "-1", "+1", "#12345", "#1234567", "#12345g", "#+1+2+3", "#é0000", "navy",
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
}

#[test]
fn rgb_maps_to_the_nearest_of_the_256_colours() {
    for (rgb, index) in [
        ([0, 0, 0], 16),
        ([255, 255, 255], 231),
        ([0, 0, 128], 18),
        ([95, 135, 175], 67),
        ([128, 128, 128], 244),
        ([8, 8, 8], 232),
        ([238, 238, 238], 255),
        ([254, 1, 1], 196),
    ] {
        let [red, green, blue] = rgb;
        assert_eq!(
            to_256(Color::Rgb(red, green, blue)),
            Color::Indexed(index),
            "{rgb:?}"
        );
    }
    assert_eq!(to_256(Color::LightCyan), Color::LightCyan);
    assert_eq!(to_256(Color::Indexed(5)), Color::Indexed(5));
}

fn environment(entries: &'static [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
    move |name| {
        entries
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| OsString::from(value))
    }
}

#[test]
fn the_terminal_declares_truecolor_and_no_color_in_its_environment() {
    let bare = Display::detect(environment(&[]));
    assert_eq!((bare.truecolor, bare.no_color), (false, false));
    for value in ["truecolor", "24bit", "TrueColor"] {
        let found =
            Display::detect(move |name| (name == "COLORTERM").then(|| OsString::from(value)));
        assert!(found.truecolor, "{value}");
    }
    assert!(!Display::detect(environment(&[("COLORTERM", "yes")])).truecolor);
    assert!(Display::detect(environment(&[("NO_COLOR", "1")])).no_color);
    assert!(!Display::detect(environment(&[("NO_COLOR", "")])).no_color);
    assert_eq!(
        Display::default(),
        Display {
            no_color: false,
            truecolor: true
        }
    );
}
