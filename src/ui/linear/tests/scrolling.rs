//! Scrolling through soft wraps and hard breaks uses the same visual rows.

use super::*;
use crate::ui::linear::description::viewport;

#[test]
fn a_single_long_paragraph_can_scroll_past_the_first_screen() {
    let mut dialog = Dialog::default();
    let mut sample = issue(7);
    sample.description = format!("{}End of paragraph", "x".repeat(72 * 12));
    dialog.issues.push(sample);
    dialog.mode = Mode::Detail { scroll: 0 };
    assert!(!screen(&mut dialog).contains("End of paragraph"));
    dialog.mode = Mode::Detail { scroll: 1 };
    let next = screen(&mut dialog);
    assert!(next.contains("End of paragraph") && next.contains("DEMO-7"));
    dialog.mode = Mode::Detail { scroll: usize::MAX };
    let last = screen(&mut dialog);
    assert!(last.contains("End of paragraph") && !last.contains("xxxx"));
    assert!(matches!(dialog.mode, Mode::Detail { scroll: 12 }));
    let wider = buffer_text(&draw(&mut dialog, (108, 24)).0);
    assert!(wider.contains("End of paragraph"));
    assert!(matches!(dialog.mode, Mode::Detail { scroll: 8 }));
}

#[test]
fn narrow_windows_preserve_wide_glyphs_blank_lines_and_exact_width_crlf() {
    let mut scroll = 0;
    let rows = viewport("abc界yz\r\n\n1234\r\n\t567\nend", &mut scroll, 4, 10);
    assert_eq!(rows, ["abc", "界yz", "", "1234", "�567", "end"]);
    assert_eq!(scroll, 0);
    scroll = 1;
    assert_eq!(viewport("abc界yz\n\nmore", &mut scroll, 4, 2), ["界yz", ""]);
}

#[test]
fn empty_and_trailing_newlines_do_not_create_phantom_scroll_positions() {
    let mut scroll = usize::MAX;
    assert_eq!(viewport("first\nlast\n", &mut scroll, 10, 4), ["last"]);
    assert_eq!(scroll, 1);
    assert_eq!(viewport("", &mut scroll, 10, 4), Vec::<String>::new());
    assert_eq!(scroll, 0);
}

#[test]
fn a_standalone_carriage_return_is_sanitized_without_breaking_the_line() {
    let mut scroll = 0;
    assert_eq!(viewport("a\rb\r\nc", &mut scroll, 3, 2), ["a�b", "c"]);
}
