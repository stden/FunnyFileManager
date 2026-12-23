//! Whether the current process runs as a standard user or root.

/// Whether FFM runs as root.
///
/// It decides whether this shell can overwrite anything, which is what `#`
/// means, and whether `[` in the task list lowers a priority at once or asks
/// first, since only root can raise it again.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Privilege {
    #[default]
    User,
    Root,
}

impl Privilege {
    /// Constructs a `Privilege` value from an explicit root flag.
    #[must_use]
    pub const fn from_root_flag(is_root: bool) -> Self {
        if is_root {
            Self::Root
        } else {
            Self::User
        }
    }
}
