//! Known CLI profiles and their fixed user directories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiClient {
    Codex,
    Gemini,
    Claude,
}
impl AiClient {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Gemini => "Gemini CLI",
            Self::Claude => "Claude Code",
        }
    }
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Codex => ".codex",
            Self::Gemini => ".gemini",
            Self::Claude => ".claude",
        }
    }
}
