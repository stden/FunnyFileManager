use super::*;

mod hardening;

fn no_env(_: &str) -> Option<String> {
    None
}

fn s(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

#[test]
fn defaults_to_stdio_when_http_not_enabled() {
    let CliAction::Run(run) = parse_args(&[], no_env).unwrap() else {
        panic!("expected run");
    };
    assert_eq!(run.transport, TransportConfig::Stdio);
    assert_eq!(run.server, ServerCliOptions::default());
}

#[test]
fn help_and_version_actions_work() {
    let Ok(CliAction::Help(help)) = parse_args(&s(&["--help"]), no_env) else {
        panic!("expected help");
    };
    assert!(help.contains("--http") && help.contains("--token-file") && help.contains("--tools"));
    assert!(help.contains("ChatGPT") && help.contains("Claude") && help.contains("Grok"));
    assert!(matches!(
        parse_args(&s(&["-h"]), no_env),
        Ok(CliAction::Help(_))
    ));
    let Ok(CliAction::Version(ver)) = parse_args(&s(&["--version"]), no_env) else {
        panic!("expected version");
    };
    assert!(ver.starts_with("ffm-mcp "));
    assert!(matches!(
        parse_args(&s(&["-V"]), no_env),
        Ok(CliAction::Version(_))
    ));
}

#[test]
fn http_flag_without_addr_uses_default_and_next_flag_still_parses() {
    let CliAction::Run(run) =
        parse_args(&s(&["--http", "--stateless", "--log-json"]), no_env).unwrap()
    else {
        panic!("expected run");
    };
    let TransportConfig::Http(cfg) = run.transport else {
        panic!("expected http config");
    };
    assert_eq!(cfg.addr, DEFAULT_HTTP_ADDR.parse().unwrap());
    assert_eq!(cfg.path, "/mcp");
    assert_eq!(cfg.token, None);
    assert!(cfg.stateless);
    assert!(run.server.log_json);
}

#[test]
fn parses_http_env_and_list_flags() {
    let env = |key: &str| match key {
        "FFM_MCP_HTTP_ADDR" => Some("127.0.0.1:9000".to_owned()),
        "FFM_MCP_HTTP_PATH" => Some("api/mcp/".to_owned()),
        "FFM_MCP_AUTH_TOKEN" => Some(" env-secret ".to_owned()),
        "FFM_MCP_ALLOWED_HOSTS" => Some("a.example, b.example".to_owned()),
        "FFM_MCP_ALLOWED_ORIGINS" => Some("https://chatgpt.com".to_owned()),
        "FFM_MCP_HTTP_STATELESS" | "FFM_MCP_LOG_JSON" => Some("1".to_owned()),
        _ => None,
    };
    let flags = s(&[
        "--allow-host",
        "c.example",
        "--allow-origin=https://claude.ai",
    ]);
    let CliAction::Run(run) = parse_args(&flags, env).unwrap() else {
        panic!("expected run");
    };
    let TransportConfig::Http(cfg) = run.transport else {
        panic!("expected http config");
    };
    assert_eq!(cfg.addr, "127.0.0.1:9000".parse().unwrap());
    assert_eq!(cfg.path, "/api/mcp");
    assert_eq!(cfg.token.as_deref(), Some("env-secret"));
    assert!(!cfg.token_from_cli && cfg.stateless && run.server.log_json);
    assert_eq!(cfg.allowed_hosts, ["a.example", "b.example", "c.example"]);
    assert_eq!(
        cfg.allowed_origins,
        ["https://chatgpt.com", "https://claude.ai"]
    );
}

#[test]
fn parses_server_and_limit_env_vars() {
    let env = |key: &str| match key {
        "FFM_MCP_HTTP_ADDR" => Some("127.0.0.1:9000".to_owned()),
        "FFM_MCP_TOOLS" => Some("core,s3".to_owned()),
        "FFM_MCP_DISABLED_TOOLS" => Some("s3_delete".to_owned()),
        "FFM_MCP_HTTP_MAX_CONNECTIONS" => Some("64".to_owned()),
        "FFM_MCP_HTTP_MAX_BODY_BYTES" => Some("2048".to_owned()),
        "FFM_MCP_HTTP_AUTH_RATE_LIMIT" => Some("5".to_owned()),
        "FFM_MCP_REQUEST_TIMEOUT_SECS" => Some("30".to_owned()),
        _ => None,
    };
    let CliAction::Run(run) = parse_args(&[], env).unwrap() else {
        panic!("expected run");
    };
    let TransportConfig::Http(cfg) = run.transport else {
        panic!("expected http config");
    };
    assert_eq!(cfg.limits.max_connections, 64);
    assert_eq!(cfg.limits.max_body_bytes, 2048);
    assert_eq!(cfg.limits.auth_rate_limit_per_min, 5);
    assert_eq!(run.server.tools, vec!["core", "s3"]);
    assert_eq!(run.server.disable_tools, vec!["s3_delete"]);
    assert_eq!(run.server.request_timeout_secs, 30);
}

#[test]
fn token_file_and_hardening_flags_satisfy_non_loopback() {
    let flags = s(&[
        "--http=0.0.0.0:9100",
        "--path=/",
        "--token-file=/etc/ffm/token",
        "--tools=core,write",
        "--disable-tools",
        "delete,replace",
        "--max-connections=32",
        "--max-body-bytes",
        "4096",
        "--auth-rate-limit=0",
        "--request-timeout-secs=0",
    ]);
    let CliAction::Run(run) = parse_args(&flags, no_env).unwrap() else {
        panic!("expected run");
    };
    let TransportConfig::Http(cfg) = run.transport else {
        panic!("expected http config");
    };
    assert_eq!(cfg.token, None);
    assert_eq!(
        cfg.token_file.as_deref(),
        Some(std::path::Path::new("/etc/ffm/token"))
    );
    assert!(!cfg.token_from_cli);
    assert_eq!(cfg.limits.max_connections, 32);
    assert_eq!(cfg.limits.max_body_bytes, 4096);
    assert_eq!(run.server.tools, vec!["core", "write"]);
    assert_eq!(run.server.disable_tools, vec!["delete", "replace"]);
}

#[test]
fn cli_token_overrides_env_token_file() {
    let CliAction::Run(run) =
        parse_args(&s(&["--http=0.0.0.0:9100", "--token", "cli-secret"]), |k| {
            (k == "FFM_MCP_AUTH_TOKEN_FILE").then(|| "/env/tok".to_owned())
        })
        .unwrap()
    else {
        panic!("expected run");
    };
    let TransportConfig::Http(cfg) = run.transport else {
        panic!("expected http");
    };
    assert!(cfg.token_from_cli);
    assert_eq!(cfg.token_file, None);
}

#[test]
fn rejects_missing_values_for_token_and_allow_flags() {
    for flag in ["--token", "--allow-host", "--allow-origin"] {
        let error = parse_args(&s(&["--http", flag]), no_env).unwrap_err();
        assert!(error.contains(&format!("missing value for {flag}")));
    }
}
