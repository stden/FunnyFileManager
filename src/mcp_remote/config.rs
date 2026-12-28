//! Purpose: Discover Streamable HTTP MCP servers from Claude Code, Kiro, and `ffm.yml`.

mod paths;

pub use paths::discover_scoped;
pub use paths::expand_template;
#[cfg(test)]
pub use paths::{discover, split_config_paths};

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::values::mcp_remote::{HttpMcpServer, McpRemoteError, TlsEnvOverride, TlsPolicy};

/// Default TLS rule applied when a server entry omits `tls_verify` or `ca_cert`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlsDefaultMode {
    Verify,
    EnforceVerify,
    Insecure,
}

/// Inherited TLS settings applied while parsing an MCP config source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TlsDefaults<'a> {
    pub mode: TlsDefaultMode,
    pub ca_cert: Option<&'a Path>,
}

impl<'a> TlsDefaults<'a> {
    pub const STRICT: Self = Self {
        mode: TlsDefaultMode::EnforceVerify,
        ca_cert: None,
    };

    pub(super) const fn from_settings(
        tls_override: TlsEnvOverride,
        yaml_verify: Option<bool>,
        ca_cert: Option<&'a Path>,
    ) -> Self {
        let mode = match tls_override {
            TlsEnvOverride::EnforceVerify => TlsDefaultMode::EnforceVerify,
            TlsEnvOverride::AllowInsecure => TlsDefaultMode::Insecure,
            TlsEnvOverride::Inherit => match yaml_verify {
                Some(false) => TlsDefaultMode::Insecure,
                Some(true) | None => TlsDefaultMode::Verify,
            },
        };
        Self { mode, ca_cert }
    }

    pub(super) fn resolve(self, raw_verify: Option<bool>, raw_ca: Option<PathBuf>) -> TlsPolicy {
        let verify = match self.mode {
            TlsDefaultMode::EnforceVerify => true,
            TlsDefaultMode::Verify => raw_verify.unwrap_or(true),
            TlsDefaultMode::Insecure => raw_verify.unwrap_or(false),
        };
        if verify {
            TlsPolicy::Verify {
                ca_cert: raw_ca.or_else(|| self.ca_cert.map(Path::to_path_buf)),
            }
        } else {
            TlsPolicy::Insecure
        }
    }
}

/// Optional `ffm.yml` fields for external MCP JSON configs and inline HTTP MCP servers.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct YamlMcpSettings {
    #[serde(rename = "mcp_configs")]
    pub configs: Vec<PathBuf>,
    #[serde(rename = "mcp_servers")]
    pub servers: BTreeMap<String, RawServer>,
    #[serde(rename = "mcp_tls_verify")]
    pub tls_verify: Option<bool>,
    #[serde(rename = "mcp_ca_cert")]
    pub ca_cert: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RawServer {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub url: Option<String>,
    pub headers: BTreeMap<String, String>,
    #[serde(alias = "disabledTools")]
    pub disabled_tools: Vec<String>,
    pub disabled: bool,
    #[serde(alias = "tlsVerify")]
    pub tls_verify: Option<bool>,
    #[serde(alias = "caCert")]
    pub ca_cert: Option<PathBuf>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct McpJsonFile {
    #[serde(rename = "mcpServers")]
    mcp_servers: BTreeMap<String, RawServer>,
}

/// Parse HTTP MCP server entries from a Claude Code / Kiro JSON config string.
pub fn parse_mcp_json(
    text: &str,
    source: &str,
    defaults: TlsDefaults<'_>,
) -> Result<Vec<HttpMcpServer>, McpRemoteError> {
    let parsed: McpJsonFile = serde_json::from_str(text)
        .map_err(|err| McpRemoteError::Config(format!("Invalid MCP JSON {source}: {err}")))?;
    Ok(parsed
        .mcp_servers
        .into_iter()
        .filter_map(|(name, raw)| to_server(name, raw, source, defaults))
        .collect())
}

pub(super) fn to_server(
    name: String,
    raw: RawServer,
    source: &str,
    defaults: TlsDefaults<'_>,
) -> Option<HttpMcpServer> {
    if raw.disabled {
        return None;
    }
    let is_http = raw.kind.as_deref().is_some_and(|k| {
        matches!(
            k.to_ascii_lowercase().as_str(),
            "http" | "streamable-http" | "streamablehttp"
        )
    });
    if !is_http {
        return None;
    }
    let url = raw
        .url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())?;
    Some(HttpMcpServer {
        name,
        url: url.to_owned(),
        headers: raw.headers,
        disabled_tools: raw.disabled_tools,
        source: source.to_owned(),
        tls: defaults.resolve(raw.tls_verify, raw.ca_cert),
    })
}

/// Load optional MCP settings (`mcp_configs`, `mcp_servers`, TLS overrides) from `ffm.yml`.
pub fn load_yaml_settings(path: &Path) -> io::Result<YamlMcpSettings> {
    let Some(stored) = crate::config::document::read_yaml(path)? else {
        return Ok(YamlMcpSettings::default());
    };
    stored.parse()
}
