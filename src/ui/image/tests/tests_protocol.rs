//! Purpose: Which protocol the screen is drawn with, and what reaches it.

use super::*;

fn display(protocol: Option<&str>, term: &str, cell: fn() -> Option<(u16, u16)>) -> Display {
    Display::from_environment(
        |name| match name {
            "FFM_IMAGE_PROTOCOL" => protocol.map(str::to_owned),
            "TERM" => Some(term.to_owned()),
            _ => None,
        },
        cell,
    )
}

fn sized() -> Option<(u16, u16)> {
    Some((10, 20))
}

fn unsized_cell() -> Option<(u16, u16)> {
    None
}

fn mode() -> Mode {
    RENDERER.with_borrow(Renderer::mode)
}

#[test]
fn without_a_live_terminal_images_stay_half_blocks() {
    set_preference("kitty");
    assert_eq!(mode(), Mode::Halfblocks);
}

#[test]
fn the_setting_chooses_and_the_variable_overrides_it() {
    attach(display(None, "xterm-kitty", sized));
    assert_eq!(mode(), Mode::Kitty);
    set_preference("iterm2");
    assert_eq!(mode(), Mode::Iterm2);
    set_preference("something else");
    assert_eq!(mode(), Mode::Kitty, "an unknown setting is automatic");

    attach(display(Some("sixel"), "xterm-kitty", sized));
    set_preference("iterm2");
    assert_eq!(mode(), Mode::Sixel);
    attach(display(Some("auto"), "xterm-kitty", sized));
    assert_eq!(mode(), Mode::Kitty);
    attach(display(Some("unknown"), "xterm-kitty", sized));
    assert_eq!(mode(), Mode::Halfblocks);
    attach(display(Some(""), "xterm-kitty", sized));
    assert_eq!(mode(), Mode::Iterm2, "an empty variable is unset");
}

#[test]
fn detected_sixel_needs_a_known_cell_size_and_an_explicit_one_does_not() {
    attach(display(None, "foot", sized));
    assert_eq!(mode(), Mode::Sixel);
    attach(display(None, "foot", unsized_cell));
    assert_eq!(mode(), Mode::Halfblocks);
    set_preference("sixel");
    assert_eq!(mode(), Mode::Sixel);
}

#[test]
fn a_cell_is_the_window_divided_by_its_rows_and_columns() {
    let window = |columns, rows, width, height| {
        display::cell_of(&crossterm::terminal::WindowSize {
            rows,
            columns,
            width,
            height,
        })
    };
    assert_eq!(window(80, 24, 800, 480), Some((10, 20)));
    assert_eq!(window(80, 24, 0, 0), None);
    assert_eq!(window(0, 0, 800, 480), None);
    assert_eq!(window(80, 24, 800, 0), None);
    assert_eq!(
        display::window_cell_from(|| Ok(crossterm::terminal::WindowSize {
            rows: 24,
            columns: 80,
            width: 800,
            height: 480,
        })),
        Some((10, 20))
    );
    assert_eq!(
        display::window_cell_from(|| Err(std::io::Error::other("no tty"))),
        None
    );
}

#[test]
fn attaching_the_real_terminal_reads_the_environment() {
    attach_live();
    RENDERER.with_borrow(|renderer| assert!(renderer.display.is_some()));
    // Nothing to report without a terminal, and never an empty cell with one.
    if let Some((width, height)) = display::window_cell() {
        assert!(width > 0 && height > 0);
    }
}

/// The kitty transmission lives in the first cell of every frame: the buffer
/// diff sends it again only when the screen lost it, after a popup or a
/// cleared terminal.
#[test]
fn a_kitty_image_keeps_its_transmission_in_the_first_cell() {
    attach(display(None, "xterm-kitty", sized));
    let red = image(1, 1, &[255, 0, 0, 255]);
    let area = Rect::new(0, 0, 8, 4);
    let mut terminal = Terminal::new(TestBackend::new(8, 4)).expect("terminal");
    draw_image(&mut terminal, area, &red);
    wait_for_protocol();
    let mut drawn = Vec::new();
    for _ in 0..2 {
        draw_image(&mut terminal, area, &red);
        drawn.push(terminal.backend().buffer()[(0, 0)].symbol().to_owned());
    }
    assert!(drawn[0].starts_with("\x1b_G"));
    assert!(drawn[0].contains('\u{10EEEE}'));
    assert_eq!(drawn[0], drawn[1]);
    clear();
}

#[test]
fn drawing_the_screen_applies_the_image_setting() {
    attach(display(None, "xterm-kitty", sized));
    let mut app = crate::models::App::new().expect("app");
    app.settings
        .set(crate::menu::SettingsPage::Images, "iterm2")
        .expect("setting");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("terminal");
    terminal
        .draw(|frame| crate::ui::ui(frame, &mut app))
        .expect("draw");
    assert_eq!(mode(), Mode::Iterm2);
}
