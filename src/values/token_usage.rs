//! Provider identities and token usage summary types.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    OpenAi,
    Anthropic,
    OpenRouter,
}

impl Provider {
    pub const ALL: [Self; 3] = [Self::OpenAi, Self::Anthropic, Self::OpenRouter];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OpenAi => "OpenAI",
            Self::Anthropic => "Anthropic",
            Self::OpenRouter => "OpenRouter",
        }
    }

    #[must_use]
    pub const fn key_variable(self) -> &'static str {
        match self {
            Self::OpenAi => "OPENAI_ADMIN_KEY",
            Self::Anthropic => "ANTHROPIC_ADMIN_KEY",
            Self::OpenRouter => "OPENROUTER_MANAGEMENT_KEY",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(transparent)]
pub struct Tokens(u64);

impl Tokens {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn count(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(total) => Some(Self(total)),
            None => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageTotals {
    pub input: Tokens,
    pub output: Tokens,
    pub cached: Option<Tokens>,
    pub requests: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageError {
    MissingKey,
    Disabled,
    AccessDenied,
    RateLimited,
    Network,
    InvalidResponse,
    Limit,
    Worker,
}

impl UsageError {
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Disabled => "Unavailable in replay or isolated sessions",
            Self::MissingKey => "Not configured",
            Self::AccessDenied => "Access denied: admin/management key required",
            Self::RateLimited => "Rate limited; retry later",
            Self::Network => "Network request failed",
            Self::InvalidResponse => "Unsupported provider response",
            Self::Limit => "Report exceeded its time, size or pagination limit",
            Self::Worker => "Usage worker failed",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProviderUsage {
    pub provider: Provider,
    pub result: Result<UsageTotals, UsageError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageState {
    Queued,
    Loading,
    Ready,
}

#[derive(Clone, Copy, Default)]
pub enum UsageAccess {
    #[default]
    Offline,
    Network,
}
