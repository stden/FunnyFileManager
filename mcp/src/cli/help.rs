//! Purpose: Version and help banner strings for `ffm-mcp`.

pub(super) const VERSION_TEXT: &str = concat!("ffm-mcp ", env!("CARGO_PKG_VERSION"));

pub(super) const HELP_TEXT: &str = "\
ffm-mcp — FunnyFileManager MCP server (ChatGPT, Claude, Grok, Codex, Junie, Kiro)

USAGE:
  ffm-mcp [OPTIONS]

OPTIONS (default: stdio JSON-RPC for local clients):
  --http [ADDR]                Serve Streamable HTTP instead of stdio (default: 127.0.0.1:8765)
  --path PATH                  HTTP MCP endpoint path (default: /mcp)
  --token TOKEN                Require Authorization: Bearer <TOKEN> (mandatory off loopback)
  --token-file PATH            Read Bearer token from file instead of argv
  --allow-host HOST            Additional allowed HTTP Host header (repeatable)
  --allow-origin ORIGIN        Allowed CORS Origin header (repeatable)
  --stateless                  Prefer stateless JSON responses (for ChatGPT, Claude.ai, Grok)
  --tools GROUPS               Comma-separated tool groups to enable (repeatable)
  --disable-tools NAMES        Comma-separated tool names to disable (repeatable)
  --max-connections N          Max concurrent HTTP connections (default: 128, min: 1)
  --max-body-bytes N           Max HTTP POST body size in bytes (default: 4194304, min: 1024)
  --auth-rate-limit N          Max Bearer failures/min/IP before 429 (default: 20, 0=off)
  --request-timeout-secs N     Per-tool execution timeout in seconds (default: 120, 0=off)
  --log-json                   Emit single-line JSON logs to stderr
  -h, --help                   Print this help message
  -V, --version                Print version information

TOOL GROUPS:
  core, write, search, batch, bookmarks, symlinks, analysis, s3, keepass, system, session

ENVIRONMENT:
  FFM_MCP_ROOT                 Allowed root directory (default: current working directory)
  FFM_MCP_READONLY=1           Disable write/delete/session tools
  FFM_MCP_ALLOW_KDBX=1         Enable read-only KeePass export tool (kbdx)
  FFM_MCP_ALLOW_APPLICATION=1  Enable ffm_session_* headless application tools
  FFM_MCP_HTTP_ADDR            Bind address (enables HTTP mode when set)
  FFM_MCP_HTTP_PATH            HTTP MCP endpoint path
  FFM_MCP_AUTH_TOKEN           Bearer token for HTTP mode
  FFM_MCP_AUTH_TOKEN_FILE      Path to file containing Bearer token
  FFM_MCP_ALLOWED_HOSTS        Comma-separated allowed Host headers
  FFM_MCP_ALLOWED_ORIGINS      Comma-separated allowed CORS Origin headers
  FFM_MCP_HTTP_STATELESS=1     Enable stateless JSON responses
  FFM_MCP_TOOLS                Comma-separated enabled tool groups
  FFM_MCP_DISABLED_TOOLS       Comma-separated disabled tool names
  FFM_MCP_HTTP_MAX_CONNECTIONS Max concurrent HTTP connections
  FFM_MCP_HTTP_MAX_BODY_BYTES  Max HTTP POST body size in bytes
  FFM_MCP_HTTP_AUTH_RATE_LIMIT Max Bearer failures/min/IP before 429
  FFM_MCP_REQUEST_TIMEOUT_SECS Per-tool timeout in seconds
  FFM_MCP_LOG_JSON=1           Emit single-line JSON logs to stderr";
