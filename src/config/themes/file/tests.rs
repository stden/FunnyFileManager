//! A theme file: what it may say and how a mistake in it is reported.

use super::*;

fn error(text: &str) -> String {
    parse_theme(text).unwrap_err()
}

#[test]
fn slots_left_out_come_from_the_base_theme() {
    let text = "name: ocean\nbase: midnight-commander\ncolors:\n  panel_bg: \"#002b36\"\n  \
                cursor_bg: 24\n  cursor_fg: light-yellow\n";
    let (name, palette) = parse_theme(text).unwrap();
    assert_eq!(name, "ocean");
    let base = builtin("midnight-commander").unwrap();
    for slot in Slot::ALL {
        let expected = match slot {
            Slot::PanelBg => Color::Rgb(0, 43, 54),
            Slot::CursorBg => Color::Indexed(24),
            Slot::CursorFg => Color::LightYellow,
            other => base.get(other),
        };
        assert_eq!(palette.get(slot), expected, "{}", slot.name());
    }
}

#[test]
fn a_file_with_only_a_name_is_the_far_scheme() {
    let (_, palette) = parse_theme("name: plain\n").unwrap();
    assert_eq!(Some(palette), builtin(BASE));
}

/// A theme file and what the error for it must name.
const MISTAKES: [(&str, &str); 14] = [
    ("colors: {}\n", "name"),
    ("name: a\nshell: rm\n", "shell"),
    (
        "name: a\ncolors:\n  panel_bg: navy\n",
        "colors.panel_bg: \"navy\"",
    ),
    (
        "name: a\ncolors:\n  panel_bg: 256\n",
        "colors.panel_bg: 256",
    ),
    (
        "name: a\ncolors:\n  panel_bg: #002b36\n",
        "colors.panel_bg: expected",
    ),
    (
        "name: a\ncolors:\n  panel_bg: [1]\n",
        "colors.panel_bg: expected",
    ),
    (
        "name: a\ncolors:\n  panel: red\n",
        "colors: unknown slot \"panel\"",
    ),
    ("name: a\ncolors:\n  1: red\n", "colors: unknown slot"),
    (
        "name: a\nbase: other\n",
        "base: unknown built-in theme \"other\"",
    ),
    ("name: \"\"\n", "name:"),
    ("name: blue\n", "name: \"blue\" is reserved"),
    ("name: Light\n", "name: \"Light\" is reserved"),
    ("name: a/b\n", "name:"),
    ("name: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n", "name:"),
];

#[test]
fn a_mistake_names_the_field() {
    for (text, part) in MISTAKES {
        let found = error(text);
        assert!(found.contains(part), "{text:?}: {found}");
    }
}

#[test]
fn the_example_in_the_guide_loads() {
    for guide in [
        include_str!("../../../../docs/themes.md"),
        include_str!("../../../../docs/themes.ru.md"),
    ] {
        // A Windows checkout may end its lines with CRLF.
        let guide = guide.replace('\r', "");
        let example = guide
            .split_once("```yaml\n")
            .and_then(|(_, rest)| rest.split_once("```"))
            .unwrap()
            .0;
        assert_eq!(parse_theme(example).unwrap().0, "ocean");
    }
}
