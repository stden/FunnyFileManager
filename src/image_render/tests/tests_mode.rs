//! Purpose: The protocol setting and the terminal it is detected from.

use super::*;

fn detected(variables: &[(&str, &str)]) -> Mode {
    detect(|name| {
        variables
            .iter()
            .find(|(variable, _)| *variable == name)
            .map(|(_, value)| (*value).to_owned())
    })
}

#[test]
fn every_setting_value_names_a_choice() {
    for (text, choice) in [
        ("auto", Choice::Auto),
        ("halfblocks", Choice::Halfblocks),
        ("iterm2", Choice::Iterm2),
        ("ITERM2", Choice::Iterm2),
        ("kitty", Choice::Kitty),
        ("Sixel", Choice::Sixel),
    ] {
        assert_eq!(Choice::parse(text), Some(choice), "{text}");
    }
    assert_eq!(Choice::parse(""), None);
    assert_eq!(Choice::parse("unknown"), None);
}

#[test]
fn an_explicit_choice_wins_over_the_detected_protocol() {
    for (choice, mode) in [
        (Choice::Auto, Mode::Sixel),
        (Choice::Halfblocks, Mode::Halfblocks),
        (Choice::Iterm2, Mode::Iterm2),
        (Choice::Kitty, Mode::Kitty),
        (Choice::Sixel, Mode::Sixel),
    ] {
        assert_eq!(choice.mode(Mode::Sixel), mode, "{choice:?}");
    }
}

#[test]
fn each_terminal_gets_the_protocol_it_supports() {
    for (variables, mode) in [
        (&[("TERM", "xterm-kitty")][..], Mode::Kitty),
        (&[("TERM", "xterm-ghostty")], Mode::Kitty),
        (&[("TERM", "foot")], Mode::Sixel),
        (&[("TERM", "foot-extra")], Mode::Sixel),
        (&[("TERM_PROGRAM", "ghostty")], Mode::Kitty),
        (&[("TERM_PROGRAM", "WezTerm")], Mode::Iterm2),
        (&[("TERM_PROGRAM", "iTerm.app")], Mode::Iterm2),
        (&[("LC_TERMINAL", "iTerm2")], Mode::Iterm2),
        (&[("KITTY_WINDOW_ID", "1")], Mode::Kitty),
        (&[("WEZTERM_EXECUTABLE", "/usr/bin/wezterm")], Mode::Iterm2),
        (&[("GHOSTTY_RESOURCES_DIR", "/share")], Mode::Kitty),
        (&[("ITERM_SESSION_ID", "w0t0p0")], Mode::Iterm2),
    ] {
        assert_eq!(detected(variables), mode, "{variables:?}");
    }
}

#[test]
fn doubtful_terminals_get_half_blocks() {
    for variables in [
        &[][..],
        &[("TERM", "xterm-256color")],
        &[("WT_SESSION", "guid")],
        &[("TERM_PROGRAM", "Apple_Terminal")],
        // VS Code started from kitty inherits kitty's variables.
        &[("TERM_PROGRAM", "vscode"), ("KITTY_WINDOW_ID", "1")],
        &[("KITTY_WINDOW_ID", "")],
    ] {
        assert_eq!(detected(variables), Mode::Halfblocks, "{variables:?}");
    }
}

#[test]
fn multiplexers_get_half_blocks_whatever_runs_them() {
    for variables in [
        &[("TMUX", "/tmp/tmux-1/default,1,0"), ("TERM", "xterm-kitty")][..],
        &[("STY", "1.pts"), ("TERM_PROGRAM", "iTerm.app")],
        &[("ZELLIJ", "0"), ("KITTY_WINDOW_ID", "1")],
        // Over SSH from a multiplexer only TERM says so.
        &[("TERM", "tmux-256color"), ("LC_TERMINAL", "iTerm2")],
        &[("TERM", "screen"), ("LC_TERMINAL", "iTerm2")],
    ] {
        assert_eq!(detected(variables), Mode::Halfblocks, "{variables:?}");
    }
}

#[test]
fn over_ssh_only_what_the_connection_carries_is_trusted() {
    let ssh = ("SSH_TTY", "/dev/pts/1");
    assert_eq!(detected(&[ssh, ("TERM", "xterm-kitty")]), Mode::Kitty);
    assert_eq!(detected(&[ssh, ("LC_TERMINAL", "iTerm2")]), Mode::Iterm2);
    for local in [
        ("KITTY_WINDOW_ID", "1"),
        ("WEZTERM_EXECUTABLE", "wezterm"),
        ("GHOSTTY_RESOURCES_DIR", "/share"),
        ("ITERM_SESSION_ID", "w0t0p0"),
    ] {
        assert_eq!(detected(&[ssh, local]), Mode::Halfblocks, "{local:?}");
    }
}
