//! Purpose: Which image protocol the terminal supports, judged by the
//! environment alone. The terminal is never queried: waiting for an answer
//! could delay the start or hang it, and a late answer would read as keys.

use super::Mode;

/// Variables a multiplexer sets for the programs inside it.
const MULTIPLEXERS: [&str; 3] = ["TMUX", "STY", "ZELLIJ"];

/// The protocol for the terminal that `env` describes, half-blocks when in
/// doubt. `env` returns a variable's value; an empty value counts as unset.
///
/// Inside tmux, screen and zellij graphics need a passthrough that FFM must
/// not switch on for the user, so they get half-blocks.
pub fn detect(env: impl Fn(&str) -> Option<String>) -> Mode {
    let read = |name: &str| env(name).filter(|value| !value.is_empty());
    let term = read("TERM").unwrap_or_default();
    if MULTIPLEXERS.iter().any(|name| read(name).is_some())
        || term.starts_with("screen")
        || term.starts_with("tmux")
    {
        return Mode::Halfblocks;
    }
    // What the terminal says about itself comes first: the variables further
    // down are inherited by a terminal started from another one.
    if let Some(mode) = by_term(&term) {
        return mode;
    }
    if let Some(program) = read("TERM_PROGRAM") {
        return by_program(&program);
    }
    if read("LC_TERMINAL").is_some_and(|name| name == "iTerm2") {
        return Mode::Iterm2;
    }
    // Over SSH these describe some other machine's terminal, if any.
    if read("SSH_TTY").is_some() {
        return Mode::Halfblocks;
    }
    by_local_variable(read)
}

fn by_term(term: &str) -> Option<Mode> {
    match term {
        "xterm-kitty" | "xterm-ghostty" => Some(Mode::Kitty),
        "foot" | "foot-extra" => Some(Mode::Sixel),
        _ => None,
    }
}

/// `WezTerm` has kitty graphics without the Unicode placeholders used here, and
/// its iTerm2 protocol is the reliable one.
fn by_program(program: &str) -> Mode {
    match program {
        "ghostty" => Mode::Kitty,
        "WezTerm" | "iTerm.app" => Mode::Iterm2,
        _ => Mode::Halfblocks,
    }
}

/// `WT_SESSION` is not here: the Windows Terminal version, and with it sixel
/// support, cannot be told from the environment.
fn by_local_variable(read: impl Fn(&str) -> Option<String>) -> Mode {
    [
        ("WEZTERM_EXECUTABLE", Mode::Iterm2),
        ("KITTY_WINDOW_ID", Mode::Kitty),
        ("GHOSTTY_RESOURCES_DIR", Mode::Kitty),
        ("ITERM_SESSION_ID", Mode::Iterm2),
    ]
    .into_iter()
    .find_map(|(name, mode)| read(name).map(|_| mode))
    .unwrap_or(Mode::Halfblocks)
}
