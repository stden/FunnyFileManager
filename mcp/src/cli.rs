//! Command-line and environment configuration for `ffm-mcp`.

mod help;
mod parse;

use std::net::SocketAddr;
use std::path::PathBuf;

use help::{HELP_TEXT, VERSION_TEXT};
use parse::{apply_value_flag, build_action, RawOptions};

/// Default bind address when `--http` is passed without an address.
pub const DEFAULT_HTTP_ADDR: &str = "127.0.0.1:8765";

/// Default Streamable HTTP endpoint path.
pub const DEFAULT_HTTP_PATH: &str = "/mcp";

/// Default limit on concurrent accepted HTTP connections.
pub const DEFAULT_MAX_CONNECTIONS: usize = 128;

/// Default maximum HTTP request body size (4 MiB).
pub const DEFAULT_MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Default per-IP Bearer auth failure limit per minute (`0` disables).
pub const DEFAULT_AUTH_RATE_LIMIT: u32 = 20;

/// Default graceful HTTP drain timeout on shutdown (seconds).
pub const DEFAULT_DRAIN_TIMEOUT_SECS: u64 = 10;

/// Default per-tool execution timeout in seconds (`0` disables).
pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 120;

/// Resource caps and shutdown drain settings for the Streamable HTTP listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpLimits {
    pub max_connections: usize,
    pub max_body_bytes: usize,
    pub auth_rate_limit_per_min: u32,
    pub drain_timeout_secs: u64,
}

impl Default for HttpLimits {
    fn default() -> Self {
        Self {
            max_connections: DEFAULT_MAX_CONNECTIONS,
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
            auth_rate_limit_per_min: DEFAULT_AUTH_RATE_LIMIT,
            drain_timeout_secs: DEFAULT_DRAIN_TIMEOUT_SECS,
        }
    }
}

/// Process-wide tool filtering, timeout, and logging behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerCliOptions {
    pub tools: Vec<String>,
    pub disable_tools: Vec<String>,
    pub request_timeout_secs: u64,
    pub log_json: bool,
}

impl Default for ServerCliOptions {
    fn default() -> Self {
        Self {
            tools: Vec::new(),
            disable_tools: Vec::new(),
            request_timeout_secs: DEFAULT_REQUEST_TIMEOUT_SECS,
            log_json: false,
        }
    }
}

/// Streamable HTTP listener configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpConfig {
    pub addr: SocketAddr,
    pub path: String,
    pub token: Option<String>,
    pub token_file: Option<PathBuf>,
    pub token_from_cli: bool,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub stateless: bool,
    pub limits: HttpLimits,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            addr: SocketAddr::from(([127, 0, 0, 1], 8765)),
            path: DEFAULT_HTTP_PATH.to_owned(),
            token: None,
            token_file: None,
            token_from_cli: false,
            allowed_hosts: Vec::new(),
            allowed_origins: Vec::new(),
            stateless: false,
            limits: HttpLimits::default(),
        }
    }
}

/// Transport selected for the server process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportConfig {
    Stdio,
    Http(HttpConfig),
}

/// Combined runtime configuration for launching the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunConfig {
    pub transport: TransportConfig,
    pub server: ServerCliOptions,
}

/// Parsed top-level CLI action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Run(Box<RunConfig>),
    Help(&'static str),
    Version(&'static str),
}

/// Parse the process command line and environment.
pub fn parse_process_args() -> Result<CliAction, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    parse_args(&args, |name| std::env::var(name).ok())
}

/// Pure argument + environment parser used by [`parse_process_args`] and tests.
pub fn parse_args(
    args: &[String],
    env: impl Fn(&str) -> Option<String>,
) -> Result<CliAction, String> {
    let mut opts = RawOptions::from_env(&env)?;
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        match arg.as_str() {
            "-h" | "--help" => return Ok(CliAction::Help(HELP_TEXT)),
            "-V" | "--version" => return Ok(CliAction::Version(VERSION_TEXT)),
            "--stateless" => opts.stateless = true,
            "--log-json" => opts.server.log_json = true,
            _ => apply_value_flag(arg, args, &mut i, &mut opts)?,
        }
        i += 1;
    }
    build_action(opts)
}

#[cfg(test)]
mod tests;
