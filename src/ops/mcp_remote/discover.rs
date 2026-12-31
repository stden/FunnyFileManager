//! Purpose: Collect MCP JSON configs from Claude Code, Kiro, and `ffm.yml` respecting sandbox isolation.

use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

use crate::mcp_clients::{Host, CLIENTS};
use crate::mcp_remote::config;
use crate::ops::mcp_install::survey::{config_path, user_config, Target};
use crate::values::mcp_remote::{HttpMcpServer, McpAccess, TlsEnvOverride};

/// Process-level MCP discovery overrides parsed from environment variables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveOverrides {
    pub extra_configs: Option<String>,
    pub tls: TlsEnvOverride,
}

/// Discover Streamable HTTP MCP services configured for the active session.
#[must_use]
pub fn discover_for(
    host: &Host,
    access: McpAccess,
    active_dir: &Path,
    yaml_path: Option<&Path>,
    overrides: &LiveOverrides,
) -> Vec<HttpMcpServer> {
    let mut user_paths = Vec::new();
    let mut project_paths = Vec::new();
    let folder = crate::mcp_clients::ProjectDir::new(active_dir.to_path_buf());
    for client in &CLIENTS {
        if let Ok(path) = user_config(host, client) {
            user_paths.push(path);
        }
        if let Some(dir) = folder.as_ref() {
            project_paths.extend(config_path(host, client, Target::CurrentFolder(dir)).ok());
        }
    }
    let resolved_yaml = yaml_path.map(Path::to_path_buf).or_else(|| {
        (access == McpAccess::Network)
            .then(crate::config::dir)
            .flatten()
            .map(|dir| dir.join(crate::config::document::FILE_NAME))
    });
    config::discover_scoped(
        &user_paths,
        &project_paths,
        resolved_yaml.as_deref(),
        overrides.extra_configs.as_deref(),
        overrides.tls,
    )
}

/// Collect live process overrides only when `McpAccess::Network` is enabled.
#[must_use]
pub fn live_overrides(access: McpAccess) -> LiveOverrides {
    if access != McpAccess::Network {
        return LiveOverrides::default();
    }
    let extra_configs = std::env::var("FFM_MCP_CONFIGS").ok();
    let tls = std::env::var("FFM_MCP_TLS_VERIFY")
        .ok()
        .map_or(TlsEnvOverride::Inherit, |v| {
            TlsEnvOverride::from_env_value(&v)
        });
    LiveOverrides { extra_configs, tls }
}

#[cfg(test)]
#[must_use]
pub fn unique_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::with_capacity(paths.len());
    for path in paths {
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

#[cfg(test)]
mod tests;
