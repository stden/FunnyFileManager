use std::net::SocketAddr;

use super::{CliAction, HttpConfig, TransportConfig, DEFAULT_HTTP_ADDR, DEFAULT_HTTP_PATH};

pub(super) struct RawHttpOptions {
    pub http: Option<String>,
    pub path: String,
    pub token: Option<String>,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub stateless: bool,
}

impl RawHttpOptions {
    pub(super) fn from_env(env: &impl Fn(&str) -> Option<String>) -> Self {
        Self {
            http: non_empty(env("FFM_MCP_HTTP_ADDR")),
            path: non_empty(env("FFM_MCP_HTTP_PATH"))
                .unwrap_or_else(|| DEFAULT_HTTP_PATH.to_owned()),
            token: non_empty(env("FFM_MCP_AUTH_TOKEN")),
            allowed_hosts: split_csv(env("FFM_MCP_ALLOWED_HOSTS")),
            allowed_origins: split_csv(env("FFM_MCP_ALLOWED_ORIGINS")),
            stateless: env("FFM_MCP_HTTP_STATELESS").as_deref() == Some("1"),
        }
    }
}

enum ValueFlag {
    Http,
    Path,
    Token,
    AllowHost,
    AllowOrigin,
}

impl ValueFlag {
    fn parse(key: &str) -> Option<Self> {
        match key {
            "--http" => Some(Self::Http),
            "--path" => Some(Self::Path),
            "--token" => Some(Self::Token),
            "--allow-host" => Some(Self::AllowHost),
            "--allow-origin" => Some(Self::AllowOrigin),
            _ => None,
        }
    }
}

pub(super) fn apply_value_flag(
    arg: &str,
    args: &[String],
    index: &mut usize,
    opts: &mut RawHttpOptions,
) -> Result<(), String> {
    let (key, inline) = arg
        .split_once('=')
        .map_or((arg, None), |(k, v)| (k, Some(v)));
    let flag = ValueFlag::parse(key)
        .ok_or_else(|| format!("unknown argument `{arg}`; pass --help for usage"))?;
    match flag {
        ValueFlag::Http => opts.http = Some(take_optional_addr(inline, args, index)?),
        ValueFlag::Path => opts.path = take_value(key, inline, args, index)?,
        ValueFlag::Token => opts.token = non_empty(Some(take_value(key, inline, args, index)?)),
        ValueFlag::AllowHost => push_list_item(
            &mut opts.allowed_hosts,
            key,
            &take_value(key, inline, args, index)?,
        )?,
        ValueFlag::AllowOrigin => push_list_item(
            &mut opts.allowed_origins,
            key,
            &take_value(key, inline, args, index)?,
        )?,
    }
    Ok(())
}

pub(super) fn build_action(opts: RawHttpOptions) -> Result<CliAction, String> {
    let Some(raw_addr) = opts.http else {
        return Ok(CliAction::Run(TransportConfig::Stdio));
    };
    let addr: SocketAddr = raw_addr
        .parse()
        .map_err(|err| format!("invalid HTTP address `{raw_addr}`: {err}"))?;
    let path = normalize_path(&opts.path)?;
    if !addr.ip().is_loopback() && opts.token.is_none() {
        return Err("non-loopback HTTP bind requires --token or FFM_MCP_AUTH_TOKEN".to_owned());
    }
    Ok(CliAction::Run(TransportConfig::Http(HttpConfig {
        addr,
        path,
        token: opts.token,
        allowed_hosts: opts.allowed_hosts,
        allowed_origins: opts.allowed_origins,
        stateless: opts.stateless,
    })))
}

fn take_optional_addr(
    inline: Option<&str>,
    args: &[String],
    index: &mut usize,
) -> Result<String, String> {
    if let Some(value) = inline {
        if value.trim().is_empty() {
            return Err("--http= requires an address".to_owned());
        }
        return Ok(value.to_owned());
    }
    if let Some(next) = args.get(*index + 1).filter(|s| !s.starts_with('-')) {
        *index += 1;
        return Ok(next.clone());
    }
    Ok(DEFAULT_HTTP_ADDR.to_owned())
}

fn take_value(
    key: &str,
    inline: Option<&str>,
    args: &[String],
    index: &mut usize,
) -> Result<String, String> {
    if let Some(value) = inline {
        return Ok(value.to_owned());
    }
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("missing value for {key}"))
}

fn push_list_item(target: &mut Vec<String>, key: &str, raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{key} value must not be empty"));
    }
    target.push(trimmed.to_owned());
    Ok(())
}

fn normalize_path(raw: &str) -> Result<String, String> {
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

fn non_empty(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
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
