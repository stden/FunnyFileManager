//! Purpose: HTTP MCP server descriptor, discovered tool metadata, and call output.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Whether background HTTP MCP requests may reach the network.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum McpAccess {
    #[default]
    Offline,
    Network,
}

/// TLS certificate verification policy for a remote HTTP MCP endpoint.
///
/// A custom CA bundle only exists when verification is enabled, and the
/// default policy always verifies certificates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TlsPolicy {
    Verify { ca_cert: Option<PathBuf> },
    Insecure,
}

impl Default for TlsPolicy {
    fn default() -> Self {
        Self::Verify { ca_cert: None }
    }
}

/// Process-level `FFM_MCP_TLS_VERIFY` override for MCP discovery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TlsEnvOverride {
    #[default]
    Inherit,
    EnforceVerify,
    AllowInsecure,
}

impl TlsEnvOverride {
    #[must_use]
    pub fn from_env_value(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "0" | "false" | "no" | "off" => Self::AllowInsecure,
            "1" | "true" | "yes" | "on" => Self::EnforceVerify,
            _ => Self::Inherit,
        }
    }
}

/// Whether an MCP `tools/call` response succeeded or reported a tool error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpCallOutcome {
    Ok,
    Error,
}

/// One Streamable HTTP MCP endpoint loaded from Claude Code, Kiro, or `ffm.yml`.
///
/// Header values hold raw templates (such as `${AGENTGATEWAY_KEY}`), never expanded secrets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpMcpServer {
    pub name: String,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub disabled_tools: Vec<String>,
    pub source: String,
    pub tls: TlsPolicy,
}

/// One tool advertised by a remote MCP server's `tools/list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// Rendered output returned by `tools/call`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCallResult {
    pub server: String,
    pub tool: String,
    pub outcome: McpCallOutcome,
    pub text: String,
}
