//! Purpose: The image protocols and the setting that chooses one of them.

/// How an image is put on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Halfblocks,
    Iterm2,
    Kitty,
    Sixel,
}

/// The image protocol setting: a named protocol, or whatever the terminal is
/// detected to support.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    Auto,
    Halfblocks,
    Iterm2,
    Kitty,
    Sixel,
}

impl Choice {
    /// The choice a setting value names, in any letter case.
    pub fn parse(value: &str) -> Option<Self> {
        [
            ("auto", Self::Auto),
            ("halfblocks", Self::Halfblocks),
            ("iterm2", Self::Iterm2),
            ("kitty", Self::Kitty),
            ("sixel", Self::Sixel),
        ]
        .into_iter()
        .find_map(|(name, choice)| value.eq_ignore_ascii_case(name).then_some(choice))
    }

    /// The protocol to draw with on a terminal detected as `detected`.
    pub fn mode(self, detected: Mode) -> Mode {
        match self {
            Self::Auto => detected,
            Self::Halfblocks => Mode::Halfblocks,
            Self::Iterm2 => Mode::Iterm2,
            Self::Kitty => Mode::Kitty,
            Self::Sixel => Mode::Sixel,
        }
    }
}
