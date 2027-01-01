//! Purpose: Environment-variable hydration for `ffm-mcp` CLI defaults.

use std::path::PathBuf;

use super::super::{HttpLimits, ServerCliOptions, DEFAULT_HTTP_PATH, DEFAULT_REQUEST_TIMEOUT_SECS};
use super::options::{parse_min_usize, parse_u32, parse_u64};
use super::RawOptions;

impl RawOptions {
    pub(in crate::cli) fn from_env(env: &impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let limits = limits_from_env(env)?;
        let server = server_from_env(env)?;
        Ok(Self {
            http: non_empty(env("FFM_MCP_HTTP_ADDR")),
            path: non_empty(env("FFM_MCP_HTTP_PATH"))
                .unwrap_or_else(|| DEFAULT_HTTP_PATH.to_owned()),
            token: non_empty(env("FFM_MCP_AUTH_TOKEN")),
            token_file: non_empty(env("FFM_MCP_AUTH_TOKEN_FILE")).map(PathBuf::from),
            token_from_cli: false,
            cli_token_file_set: false,
            allowed_hosts: split_csv(env("FFM_MCP_ALLOWED_HOSTS")),
            allowed_origins: split_csv(env("FFM_MCP_ALLOWED_ORIGINS")),
            stateless: env("FFM_MCP_HTTP_STATELESS").as_deref() == Some("1"),
            limits,
            server,
        })
    }
}

fn limits_from_env(env: &impl Fn(&str) -> Option<String>) -> Result<HttpLimits, String> {
    let defaults = HttpLimits::default();
    Ok(HttpLimits {
        max_connections: env_usize(
            env,
            "FFM_MCP_HTTP_MAX_CONNECTIONS",
            1,
            defaults.max_connections,
        )?,
        max_body_bytes: env_usize(
            env,
            "FFM_MCP_HTTP_MAX_BODY_BYTES",
            1024,
            defaults.max_body_bytes,
        )?,
        auth_rate_limit_per_min: env_u32(
            env,
            "FFM_MCP_HTTP_AUTH_RATE_LIMIT",
            defaults.auth_rate_limit_per_min,
        )?,
        drain_timeout_secs: defaults.drain_timeout_secs,
    })
}

fn server_from_env(env: &impl Fn(&str) -> Option<String>) -> Result<ServerCliOptions, String> {
    let request_timeout_secs = env_u64(
        env,
        "FFM_MCP_REQUEST_TIMEOUT_SECS",
        DEFAULT_REQUEST_TIMEOUT_SECS,
    )?;
    Ok(ServerCliOptions {
        tools: split_csv(env("FFM_MCP_TOOLS")),
        disable_tools: split_csv(env("FFM_MCP_DISABLED_TOOLS")),
        request_timeout_secs,
        log_json: env("FFM_MCP_LOG_JSON").as_deref() == Some("1"),
    })
}

pub(super) fn non_empty(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(super) fn normalize_path(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("--path must not be empty".to_owned());
    }
    let prefixed = if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    };
    let normalized = prefixed.trim_end_matches('/');
    Ok(if normalized.is_empty() {
        "/".to_owned()
    } else {
        normalized.to_owned()
    })
}

fn env_usize(
    env: &impl Fn(&str) -> Option<String>,
    name: &str,
    min: usize,
    default: usize,
) -> Result<usize, String> {
    non_empty(env(name)).map_or(Ok(default), |raw| parse_min_usize(name, &raw, min))
}

fn env_u32(env: &impl Fn(&str) -> Option<String>, name: &str, default: u32) -> Result<u32, String> {
    non_empty(env(name)).map_or(Ok(default), |raw| parse_u32(name, &raw))
}

fn env_u64(env: &impl Fn(&str) -> Option<String>, name: &str, default: u64) -> Result<u64, String> {
    non_empty(env(name)).map_or(Ok(default), |raw| parse_u64(name, &raw))
}

fn split_csv(raw: Option<String>) -> Vec<String> {
    raw.map_or_default(|text| {
        text.split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect()
    })
}
