//! Purpose: Domain value types and policies for the bounded S3 client cache.

use rmcp::ErrorData as McpError;
use std::fmt;
use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

const MAX_PROFILE_NAME_BYTES: usize = 128;

/// Validated non-empty AWS profile name safe against path traversal and control bytes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AwsProfileName(String);

impl AwsProfileName {
    /// Parses and validates `raw`, rejecting empty, oversized, traversal, or control names.
    pub fn parse(raw: &str) -> Result<Self, McpError> {
        if raw.is_empty()
            || raw.len() > MAX_PROFILE_NAME_BYTES
            || raw
                .chars()
                .any(|c| c.is_control() || matches!(c, '/' | '\\'))
            || raw.contains("..")
        {
            return Err(McpError::invalid_params("invalid AWS profile name", None));
        }
        Ok(Self(raw.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AwsProfileName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Time-to-live policy for cached S3 clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheTtl {
    Disabled,
    Bounded(Duration),
}

impl CacheTtl {
    #[must_use]
    pub const fn from_duration(ttl: Duration) -> Self {
        if ttl.is_zero() {
            Self::Disabled
        } else {
            Self::Bounded(ttl)
        }
    }

    pub(super) fn is_fresh(self, created_at: Instant, now: Instant) -> bool {
        match self {
            Self::Disabled => false,
            Self::Bounded(ttl) => now.saturating_duration_since(created_at) < ttl,
        }
    }

    pub(super) fn as_secs(self) -> u64 {
        match self {
            Self::Disabled => 0,
            Self::Bounded(ttl) => ttl.as_secs(),
        }
    }
}

/// Positive upper bound on concurrent cached S3 clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheCapacity(NonZeroUsize);

impl CacheCapacity {
    #[must_use]
    pub const fn new(limit: NonZeroUsize) -> Self {
        Self(limit)
    }

    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}
