//! Purpose: Flag parsing and validation helpers for `ffm-mcp` CLI options.

use std::net::SocketAddr;
use std::path::PathBuf;

use crate::tools::catalog::ToolFilter;

use super::{
    CliAction, HttpConfig, HttpLimits, RunConfig, ServerCliOptions, TransportConfig,
    DEFAULT_HTTP_ADDR,
};

mod env;
mod options;

use env::{non_empty, normalize_path};
use options::{
    parse_min_usize, parse_u32, parse_u64, push_csv_items, push_list_item, take_optional_addr,
    take_value, FlagKind, HttpFlag, RuntimeFlag,
};

pub(super) struct RawOptions {
    pub http: Option<String>,
    pub path: String,
    pub token: Option<String>,
    pub token_file: Option<PathBuf>,
    pub token_from_cli: bool,
    pub cli_token_file_set: bool,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub stateless: bool,
    pub limits: HttpLimits,
    pub server: ServerCliOptions,
}

pub(super) fn apply_value_flag(
    arg: &str,
    args: &[String],
    index: &mut usize,
    opts: &mut RawOptions,
) -> Result<(), String> {
    let (key, inline) = arg
        .split_once('=')
        .map_or((arg, None), |(k, v)| (k, Some(v)));
    let flag = FlagKind::parse(key)
        .ok_or_else(|| format!("unknown argument `{arg}`; pass --help for usage"))?;
    match flag {
        FlagKind::Http(http) => apply_http_flag(http, key, inline, args, index, opts),
        FlagKind::Runtime(rt) => apply_runtime_flag(rt, key, inline, args, index, opts),
    }
}

fn apply_http_flag(
    flag: HttpFlag,
    key: &str,
    inline: Option<&str>,
    args: &[String],
    index: &mut usize,
    opts: &mut RawOptions,
) -> Result<(), String> {
    match flag {
        HttpFlag::Http => {
            opts.http = Some(take_optional_addr(inline, args, index, DEFAULT_HTTP_ADDR)?);
        }
        HttpFlag::Path => opts.path = take_value(key, inline, args, index)?,
        HttpFlag::Token => apply_cli_token(opts, &take_value(key, inline, args, index)?)?,
        HttpFlag::TokenFile => {
            apply_cli_token_file(opts, key, &take_value(key, inline, args, index)?)?;
        }
        HttpFlag::AllowHost => push_list_item(
            &mut opts.allowed_hosts,
            key,
            &take_value(key, inline, args, index)?,
        )?,
        HttpFlag::AllowOrigin => push_list_item(
            &mut opts.allowed_origins,
            key,
            &take_value(key, inline, args, index)?,
        )?,
    }
    Ok(())
}

fn apply_runtime_flag(
    flag: RuntimeFlag,
    key: &str,
    inline: Option<&str>,
    args: &[String],
    index: &mut usize,
    opts: &mut RawOptions,
) -> Result<(), String> {
    let val = take_value(key, inline, args, index)?;
    match flag {
        RuntimeFlag::Tools => push_csv_items(&mut opts.server.tools, key, &val)?,
        RuntimeFlag::DisableTools => push_csv_items(&mut opts.server.disable_tools, key, &val)?,
        RuntimeFlag::MaxConnections => {
            opts.limits.max_connections = parse_min_usize(key, &val, 1)?;
        }
        RuntimeFlag::MaxBodyBytes => {
            opts.limits.max_body_bytes = parse_min_usize(key, &val, 1024)?;
        }
        RuntimeFlag::AuthRateLimit => opts.limits.auth_rate_limit_per_min = parse_u32(key, &val)?,
        RuntimeFlag::RequestTimeoutSecs => opts.server.request_timeout_secs = parse_u64(key, &val)?,
    }
    Ok(())
}

fn apply_cli_token(opts: &mut RawOptions, raw: &str) -> Result<(), String> {
    if opts.cli_token_file_set {
        return Err("pass either --token or --token-file, not both".to_owned());
    }
    opts.token = non_empty(Some(raw.to_owned()));
    opts.token_from_cli = opts.token.is_some();
    if opts.token_from_cli {
        opts.token_file = None;
    }
    Ok(())
}

fn apply_cli_token_file(opts: &mut RawOptions, key: &str, raw: &str) -> Result<(), String> {
    if opts.token_from_cli {
        return Err("pass either --token or --token-file, not both".to_owned());
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{key} value must not be empty"));
    }
    opts.token_file = Some(PathBuf::from(trimmed));
    opts.token = None;
    opts.cli_token_file_set = true;
    Ok(())
}

pub(super) fn build_action(mut opts: RawOptions) -> Result<CliAction, String> {
    drop(ToolFilter::from_names(
        &opts.server.tools,
        &opts.server.disable_tools,
    )?);
    let Some(raw_addr) = opts.http.take() else {
        return Ok(CliAction::Run(Box::new(RunConfig {
            transport: TransportConfig::Stdio,
            server: opts.server,
        })));
    };
    Ok(CliAction::Run(Box::new(build_http_run(&raw_addr, opts)?)))
}

fn build_http_run(raw_addr: &str, opts: RawOptions) -> Result<RunConfig, String> {
    let addr: SocketAddr = raw_addr
        .parse()
        .map_err(|err| format!("invalid HTTP address `{raw_addr}`: {err}"))?;
    let path = normalize_path(&opts.path)?;
    if !addr.ip().is_loopback() && opts.token.is_none() && opts.token_file.is_none() {
        return Err(
            "non-loopback HTTP bind requires --token, --token-file, or FFM_MCP_AUTH_TOKEN(_FILE)"
                .to_owned(),
        );
    }
    Ok(RunConfig {
        transport: TransportConfig::Http(HttpConfig {
            addr,
            path,
            token: opts.token,
            token_file: opts.token_file,
            token_from_cli: opts.token_from_cli,
            allowed_hosts: opts.allowed_hosts,
            allowed_origins: opts.allowed_origins,
            stateless: opts.stateless,
            limits: opts.limits,
        }),
        server: opts.server,
    })
}
