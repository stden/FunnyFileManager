//! Message split around the filesystem path it quotes.

use std::borrow::Cow;
use std::fmt;

/// A message split around the path it quotes: the words before it, the path
/// as the message spells it, and the words after it. `path` is empty for a
/// message that quotes none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathMessage<'a> {
    pub before: Cow<'a, str>,
    pub path: Cow<'a, str>,
    pub after: Cow<'a, str>,
}

impl<'a> PathMessage<'a> {
    /// A message quoting `path` between `before` and `after`.
    pub fn quoting(
        before: impl Into<Cow<'a, str>>,
        path: impl Into<Cow<'a, str>>,
        after: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            before: before.into(),
            path: path.into(),
            after: after.into(),
        }
    }
}

/// A message that quotes no path: all of it is `before`.
impl From<String> for PathMessage<'static> {
    fn from(text: String) -> Self {
        Self::quoting(text, "", "")
    }
}

impl fmt::Display for PathMessage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}{}", self.before, self.path, self.after)
    }
}
