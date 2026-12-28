//! Purpose: Server-wide security guards: feature flags read once from the
//! environment at startup and stored on `FfmServer`.
//!
//! Each guard is a dedicated domain enum (`WriteAccess`, `KdbxAccess`,
//! `ApplicationAccess`) so distinct policies cannot be swapped or inverted at
//! construction or check sites.

use rmcp::ErrorData as McpError;

/// Whether mutating filesystem and S3 tools are permitted on this server.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WriteAccess {
    #[default]
    ReadWrite,
    ReadOnly,
}

/// Whether plaintext `KeePass` export (`kbdx`) is permitted on this server.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KdbxAccess {
    #[default]
    Disabled,
    Enabled,
}

/// Whether full-authority headless application sessions (`ffm_session_*`) are permitted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ApplicationAccess {
    #[default]
    Disabled,
    Enabled,
}

/// Reads `FFM_MCP_READONLY` once at server startup.
#[must_use]
pub fn write_access_from_env() -> WriteAccess {
    if std::env::var("FFM_MCP_READONLY").as_deref() == Ok("1") {
        WriteAccess::ReadOnly
    } else {
        WriteAccess::ReadWrite
    }
}

/// Reads `FFM_MCP_ALLOW_KDBX` once at server startup.
#[must_use]
pub fn kdbx_access_from_env() -> KdbxAccess {
    if std::env::var("FFM_MCP_ALLOW_KDBX").as_deref() == Ok("1") {
        KdbxAccess::Enabled
    } else {
        KdbxAccess::Disabled
    }
}

/// Reads `FFM_MCP_ALLOW_APPLICATION` once at server startup.
#[must_use]
pub fn application_access_from_env() -> ApplicationAccess {
    if std::env::var("FFM_MCP_ALLOW_APPLICATION").as_deref() == Ok("1") {
        ApplicationAccess::Enabled
    } else {
        ApplicationAccess::Disabled
    }
}

/// Returns an error when `access` is [`WriteAccess::ReadOnly`].
pub fn require_readwrite(access: WriteAccess) -> Result<(), McpError> {
    match access {
        WriteAccess::ReadWrite => Ok(()),
        WriteAccess::ReadOnly => Err(McpError::invalid_params(
            "Server is in read-only mode (FFM_MCP_READONLY=1).",
            None,
        )),
    }
}

/// Returns an error when `access` is [`KdbxAccess::Disabled`].
pub fn require_kdbx_allowed(access: KdbxAccess) -> Result<(), McpError> {
    match access {
        KdbxAccess::Enabled => Ok(()),
        KdbxAccess::Disabled => Err(McpError::invalid_params(
            "kbdx is disabled. Set FFM_MCP_ALLOW_KDBX=1 to enable plaintext vault export.",
            None,
        )),
    }
}

/// Returns an error when `access` is [`ApplicationAccess::Disabled`].
pub fn require_application_allowed(access: ApplicationAccess) -> Result<(), McpError> {
    match access {
        ApplicationAccess::Enabled => Ok(()),
        ApplicationAccess::Disabled => Err(McpError::invalid_params(
            "Application sessions are disabled. Set FFM_MCP_ALLOW_APPLICATION=1 to enable full FFM authority.",
            None,
        )),
    }
}
