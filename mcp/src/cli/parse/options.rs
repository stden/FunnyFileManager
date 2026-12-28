//! Purpose: Low-level CLI flag tokens, string-list pushers, and bounded numeric parsers.

#[derive(Clone, Copy)]
pub(super) enum HttpFlag {
    Http,
    Path,
    Token,
    TokenFile,
    AllowHost,
    AllowOrigin,
}

#[derive(Clone, Copy)]
pub(super) enum RuntimeFlag {
    Tools,
    DisableTools,
    MaxConnections,
    MaxBodyBytes,
    AuthRateLimit,
    RequestTimeoutSecs,
}

#[derive(Clone, Copy)]
pub(super) enum FlagKind {
    Http(HttpFlag),
    Runtime(RuntimeFlag),
}

impl FlagKind {
    pub(super) fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "--http" => Self::Http(HttpFlag::Http),
            "--path" => Self::Http(HttpFlag::Path),
            "--token" => Self::Http(HttpFlag::Token),
            "--token-file" => Self::Http(HttpFlag::TokenFile),
            "--allow-host" => Self::Http(HttpFlag::AllowHost),
            "--allow-origin" => Self::Http(HttpFlag::AllowOrigin),
            "--tools" => Self::Runtime(RuntimeFlag::Tools),
            "--disable-tools" => Self::Runtime(RuntimeFlag::DisableTools),
            "--max-connections" => Self::Runtime(RuntimeFlag::MaxConnections),
            "--max-body-bytes" => Self::Runtime(RuntimeFlag::MaxBodyBytes),
            "--auth-rate-limit" => Self::Runtime(RuntimeFlag::AuthRateLimit),
            "--request-timeout-secs" => Self::Runtime(RuntimeFlag::RequestTimeoutSecs),
            _ => return None,
        })
    }
}

pub(super) fn take_optional_addr(
    inline: Option<&str>,
    args: &[String],
    index: &mut usize,
    default_addr: &str,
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
    Ok(default_addr.to_owned())
}

pub(super) fn take_value(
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

pub(super) fn push_list_item(target: &mut Vec<String>, key: &str, raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{key} value must not be empty"));
    }
    target.push(trimmed.to_owned());
    Ok(())
}

pub(super) fn push_csv_items(target: &mut Vec<String>, key: &str, raw: &str) -> Result<(), String> {
    let mut added = 0;
    for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        target.push(part.to_owned());
        added += 1;
    }
    if added == 0 {
        return Err(format!("{key} value must not be empty"));
    }
    Ok(())
}

pub(super) fn parse_min_usize(key: &str, raw: &str, min: usize) -> Result<usize, String> {
    let parsed: usize = raw
        .trim()
        .parse()
        .map_err(|_err| format!("{key} must be an integer >= {min}"))?;
    if parsed < min {
        return Err(format!("{key} must be at least {min}"));
    }
    Ok(parsed)
}

pub(super) fn parse_u32(key: &str, raw: &str) -> Result<u32, String> {
    raw.trim()
        .parse()
        .map_err(|_err| format!("{key} must be a non-negative integer"))
}

pub(super) fn parse_u64(key: &str, raw: &str) -> Result<u64, String> {
    raw.trim()
        .parse()
        .map_err(|_err| format!("{key} must be a non-negative integer"))
}
