//! Purpose: Typed server startup configuration and per-call request timeout policy.

use std::time::Duration;

use crate::guards::{ApplicationAccess, KdbxAccess, WriteAccess};
use crate::tools::catalog::ToolFilter;

const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// Per-tool execution time limit enforced by `ServerHandler::call_tool`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestTimeout {
    Unlimited,
    Limit(Duration),
}

impl Default for RequestTimeout {
    fn default() -> Self {
        Self::Limit(DEFAULT_REQUEST_TIMEOUT)
    }
}

/// Runtime overrides for [`super::FfmServer::with_options`] and [`super::FfmServer::from_env_with_options`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerOptions {
    pub write_access: WriteAccess,
    pub kdbx_access: KdbxAccess,
    pub application_access: ApplicationAccess,
    pub tool_filter: ToolFilter,
    pub request_timeout: RequestTimeout,
}
