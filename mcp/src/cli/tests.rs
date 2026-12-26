use super::*;

fn no_env(_: &str) -> Option<String> {
    None
}

fn s(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

#[test]
fn defaults_to_stdio_when_http_not_enabled() {
    assert_eq!(
        parse_args(&[], no_env),
        Ok(CliAction::Run(TransportConfig::Stdio))
    );
}

#[test]
fn help_and_version_actions_work() {
    let Ok(CliAction::Help(help)) = parse_args(&s(&["--help"]), no_env) else {
        panic!("expected help");
    };
    assert!(help.contains("--http"));
    assert!(help.contains("ChatGPT"));
    assert!(help.contains("Claude"));
    assert!(help.contains("Grok"));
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
    let action = parse_args(&s(&["--http", "--stateless"]), no_env).unwrap();
    let CliAction::Run(TransportConfig::Http(cfg)) = action else {
        panic!("expected http config");
    };
    assert_eq!(cfg.addr, DEFAULT_HTTP_ADDR.parse().unwrap());
    assert_eq!(cfg.path, "/mcp");
    assert_eq!(cfg.token, None);
    assert!(cfg.stateless);
}

#[test]
fn parses_inline_and_separate_http_options_and_env() {
    let env = |key: &str| match key {
        "FFM_MCP_HTTP_ADDR" => Some("127.0.0.1:9000".to_owned()),
        "FFM_MCP_HTTP_PATH" => Some("api/mcp/".to_owned()),
        "FFM_MCP_AUTH_TOKEN" => Some(" env-secret ".to_owned()),
        "FFM_MCP_ALLOWED_HOSTS" => Some("a.example, b.example".to_owned()),
        "FFM_MCP_ALLOWED_ORIGINS" => Some("https://chatgpt.com".to_owned()),
        "FFM_MCP_HTTP_STATELESS" => Some("1".to_owned()),
        _ => None,
    };
    let flags = s(&[
        "--allow-host",
        "c.example",
        "--allow-origin=https://claude.ai",
    ]);
    let CliAction::Run(TransportConfig::Http(cfg)) = parse_args(&flags, env).unwrap() else {
        panic!("expected http config");
    };
    assert_eq!(cfg.addr, "127.0.0.1:9000".parse().unwrap());
    assert_eq!(cfg.path, "/api/mcp");
    assert_eq!(cfg.token.as_deref(), Some("env-secret"));
    assert_eq!(
        cfg.allowed_hosts,
        vec!["a.example", "b.example", "c.example"]
    );
    assert_eq!(
        cfg.allowed_origins,
        vec!["https://chatgpt.com", "https://claude.ai"]
    );
    assert!(cfg.stateless);
}

#[test]
fn overrides_addr_path_to_root_and_clears_token_when_empty() {
    let action = parse_args(
        &s(&[
            "--http=0.0.0.0:9100",
            "--path=/",
            "--token",
            "cli-secret",
            "--allow-host=proxy.local",
        ]),
        |_| None,
    )
    .unwrap();
    let CliAction::Run(TransportConfig::Http(cfg)) = action else {
        panic!("expected http config");
    };
    assert_eq!(cfg.addr, "0.0.0.0:9100".parse().unwrap());
    assert_eq!(cfg.path, "/");
    assert_eq!(cfg.token.as_deref(), Some("cli-secret"));
    assert_eq!(cfg.allowed_hosts, vec!["proxy.local"]);

    let err = parse_args(&s(&["--http", "0.0.0.0:9100", "--token="]), no_env).unwrap_err();
    assert!(err.contains("non-loopback HTTP bind requires --token"));
}

#[test]
fn rejects_invalid_flags_and_values() {
    assert!(parse_args(&s(&["--unknown"]), no_env)
        .unwrap_err()
        .contains("unknown argument"));
    assert!(parse_args(&s(&["--http="]), no_env)
        .unwrap_err()
        .contains("--http= requires an address"));
    assert!(parse_args(&s(&["--http", "not-an-addr"]), no_env)
        .unwrap_err()
        .contains("invalid HTTP address"));
    assert!(parse_args(&s(&["--http", "--path"]), no_env)
        .unwrap_err()
        .contains("missing value for --path"));
    assert!(parse_args(&s(&["--http", "--path", "  "]), no_env)
        .unwrap_err()
        .contains("--path must not be empty"));
    assert!(parse_args(&s(&["--http", "--allow-host", " "]), no_env)
        .unwrap_err()
        .contains("--allow-host value must not be empty"));
    assert!(parse_args(&s(&["--http", "--allow-origin="]), no_env)
        .unwrap_err()
        .contains("--allow-origin value must not be empty"));
}

#[test]
fn parse_process_args_runs_without_failing_in_test_harness() {
    // Test binaries are invoked with cargo flags, or with none matching.
    drop(parse_process_args());
}

#[test]
fn rejects_missing_values_for_token_and_allow_flags() {
    for flag in ["--token", "--allow-host", "--allow-origin"] {
        let error = parse_args(&s(&["--http", flag]), no_env).unwrap_err();
        assert!(error.contains(&format!("missing value for {flag}")));
    }
}
