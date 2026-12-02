//! Command-line and environment configuration for `ffm-mcp`.

mod parse;

use std::net::SocketAddr;

use parse::{apply_value_flag, build_action, RawHttpOptions};

/// Default bind address when `--http` is passed without an address.
pub const DEFAULT_HTTP_ADDR: &str = "127.0.0.1:8765";

/// Default Streamable HTTP endpoint path.
pub const DEFAULT_HTTP_PATH: &str = "/mcp";

const VERSION_TEXT: &str = concat!("ffm-mcp ", env!("CARGO_PKG_VERSION"));

const HELP_TEXT: &str = "\
ffm-mcp — FunnyFileManager MCP server (ChatGPT, Claude, Grok, Codex, Junie, Kiro)

USAGE:
  ffm-mcp [OPTIONS]

OPTIONS (default: stdio JSON-RPC for local clients):
  --http [ADDR]          Serve Streamable HTTP instead of stdio (default: 127.0.0.1:8765)
  --path PATH            HTTP MCP endpoint path (default: /mcp)
  --token TOKEN          Require Authorization: Bearer <TOKEN> (mandatory off loopback)
  --allow-host HOST      Additional allowed HTTP Host header (repeatable)
  --allow-origin ORIGIN  Allowed CORS Origin header (repeatable)
  --stateless            Prefer stateless JSON responses (for ChatGPT, Claude.ai, Grok)
  -h, --help             Print this help message
  -V, --version          Print version information

ENVIRONMENT:
  FFM_MCP_ROOT             Allowed root directory (default: current working directory)
  FFM_MCP_READONLY=1       Disable write/delete/session tools
  FFM_MCP_HTTP_ADDR        Bind address (enables HTTP mode when set)
  FFM_MCP_HTTP_PATH        HTTP MCP endpoint path
  FFM_MCP_AUTH_TOKEN       Bearer token for HTTP mode
  FFM_MCP_ALLOWED_HOSTS    Comma-separated allowed Host headers
  FFM_MCP_ALLOWED_ORIGINS  Comma-separated allowed CORS Origin headers
  FFM_MCP_HTTP_STATELESS=1 Enable stateless JSON responses";

/// Streamable HTTP listener configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpConfig {
    pub addr: SocketAddr,
    pub path: String,
    pub token: Option<String>,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub stateless: bool,
}

/// Transport selected for the server process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportConfig {
    Stdio,
    Http(HttpConfig),
}

/// Parsed top-level CLI action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Run(TransportConfig),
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
    let mut opts = RawHttpOptions::from_env(&env);
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        match arg.as_str() {
            "-h" | "--help" => return Ok(CliAction::Help(HELP_TEXT)),
            "-V" | "--version" => return Ok(CliAction::Version(VERSION_TEXT)),
            "--stateless" => opts.stateless = true,
            _ => apply_value_flag(arg, args, &mut i, &mut opts)?,
        }
        i += 1;
    }
    build_action(opts)
}

#[cfg(test)]
mod tests;
