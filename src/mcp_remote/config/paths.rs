//! Purpose: Expand `${VAR}` MCP header templates and merge server discovery paths.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zeroize::Zeroizing;

use super::{load_yaml_settings, parse_mcp_json, to_server, TlsDefaults};
use crate::fileload::{self, Loaded};
use crate::values::mcp_remote::{HttpMcpServer, McpRemoteError, TlsEnvOverride, TlsPolicy};

#[derive(Clone, Copy)]
enum ConfigScope<'a> {
    User(TlsDefaults<'a>),
    Project,
}

/// Expand `${VAR}` references in a header template using `env`. Rejects unset or control values.
pub fn expand_template(
    template: &str,
    env: impl Fn(&str) -> Option<String>,
) -> Result<Zeroizing<String>, McpRemoteError> {
    let mut expanded = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, var_name, after)) = next_placeholder(rest)? {
        expanded.push_str(before);
        let secret = env(var_name)
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| McpRemoteError::MissingEnv(var_name.to_owned()))?;
        if secret.chars().any(char::is_control) {
            return Err(McpRemoteError::Config(format!(
                "{var_name} must not contain control characters"
            )));
        }
        expanded.push_str(&secret);
        rest = after;
    }
    expanded.push_str(rest);
    if expanded.chars().any(char::is_control) {
        return Err(McpRemoteError::Config(
            "MCP header must not contain control characters".to_owned(),
        ));
    }
    Ok(Zeroizing::new(expanded))
}

fn next_placeholder(rest: &str) -> Result<Option<(&str, &str, &str)>, McpRemoteError> {
    let Some((before, tail)) = rest.split_once("${") else {
        return Ok(None);
    };
    let Some((var_name, remainder)) = tail.split_once('}') else {
        return Err(McpRemoteError::Config(
            "Unclosed ${VAR} placeholder in MCP header template".to_owned(),
        ));
    };
    let trimmed = var_name.trim();
    if trimmed.is_empty() {
        return Err(McpRemoteError::Config(
            "Empty ${} placeholder in MCP header".to_owned(),
        ));
    }
    Ok(Some((before, trimmed, remainder)))
}

/// Parse extra semicolon/colon-separated config file paths from an env string.
#[must_use]
pub fn split_config_paths(raw: Option<&str>) -> Vec<PathBuf> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    std::env::split_paths(raw)
        .filter(|path| !path.as_os_str().is_empty())
        .collect()
}

/// Merge HTTP MCP servers from candidate JSON files, extra env paths, and `ffm.yml`.
#[cfg(test)]
#[must_use]
pub fn discover(
    json_paths: &[PathBuf],
    yaml_path: Option<&Path>,
    extra_env_paths: Option<&str>,
    tls_override: TlsEnvOverride,
) -> Vec<HttpMcpServer> {
    discover_scoped(json_paths, &[], yaml_path, extra_env_paths, tls_override)
}

/// Merge trusted user/env/YAML MCP configs followed by restricted project-local JSON configs.
#[must_use]
pub fn discover_scoped(
    user_paths: &[PathBuf],
    project_paths: &[PathBuf],
    yaml_path: Option<&Path>,
    extra_env_paths: Option<&str>,
    tls_override: TlsEnvOverride,
) -> Vec<HttpMcpServer> {
    let yaml = yaml_path
        .and_then(|p| load_yaml_settings(p).ok())
        .unwrap_or_default();
    let user_defaults =
        TlsDefaults::from_settings(tls_override, yaml.tls_verify, yaml.ca_cert.as_deref());
    let mut merged = BTreeMap::new();
    for path in user_paths
        .iter()
        .chain(yaml.configs.iter())
        .chain(split_config_paths(extra_env_paths).iter())
    {
        merge_json_file(path, ConfigScope::User(user_defaults), &mut merged);
    }
    merge_yaml_servers(yaml_path, yaml.servers, user_defaults, &mut merged);
    for path in project_paths {
        merge_json_file(path, ConfigScope::Project, &mut merged);
    }
    merged.into_values().collect()
}

fn merge_yaml_servers(
    yaml_path: Option<&Path>,
    servers: BTreeMap<String, super::RawServer>,
    defaults: TlsDefaults<'_>,
    merged: &mut BTreeMap<String, HttpMcpServer>,
) {
    let yaml_label = yaml_path.map_or_else(|| "ffm.yml".to_owned(), |p| p.display().to_string());
    for (name, raw) in servers {
        if let Some(server) = to_server(name, raw, &yaml_label, defaults) {
            merged.insert(server.name.clone(), server);
        }
    }
}

fn merge_json_file(
    path: &Path,
    scope: ConfigScope<'_>,
    merged: &mut BTreeMap<String, HttpMcpServer>,
) {
    let Some(text) = read_config_text(path) else {
        return;
    };
    let defaults = match scope {
        ConfigScope::User(defaults) => defaults,
        ConfigScope::Project => TlsDefaults::STRICT,
    };
    let label = path.display().to_string();
    let Ok(servers) = parse_mcp_json(&text, &label, defaults) else {
        return;
    };
    for server in servers {
        insert_server(merged, server, scope);
    }
}

fn insert_server(
    merged: &mut BTreeMap<String, HttpMcpServer>,
    mut server: HttpMcpServer,
    scope: ConfigScope<'_>,
) {
    match scope {
        ConfigScope::User(_) => {
            merged.insert(server.name.clone(), server);
        }
        ConfigScope::Project => {
            if merged.contains_key(&server.name) {
                return;
            }
            server.tls = TlsPolicy::Verify { ca_cert: None };
            merged.insert(server.name.clone(), server);
        }
    }
}

fn read_config_text(path: &Path) -> Option<String> {
    match fileload::read_regular(path, fileload::MAX_SMALL_FILE_BYTES) {
        Ok(Loaded::Bytes(bytes)) => String::from_utf8(bytes).ok(),
        _ => None,
    }
}
