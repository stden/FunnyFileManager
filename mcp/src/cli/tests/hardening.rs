use super::*;

#[test]
fn rejects_invalid_transport_and_token_flags() {
    for (args, expected) in [
        (s(&["--unknown"]), "unknown argument"),
        (s(&["--http="]), "--http= requires an address"),
        (s(&["--http", "not-an-addr"]), "invalid HTTP address"),
        (s(&["--http", "--path"]), "missing value for --path"),
        (s(&["--http", "--path", "  "]), "--path must not be empty"),
        (s(&["--http", "--allow-host", " "]), "must not be empty"),
        (s(&["--http", "--allow-origin="]), "must not be empty"),
        (
            s(&["--http", "0.0.0.0:9100", "--token="]),
            "non-loopback HTTP bind requires",
        ),
        (s(&["--token=a", "--token-file=b"]), "not both"),
        (s(&["--token-file=b", "--token=a"]), "not both"),
        (s(&["--token-file"]), "missing value for --token-file"),
        (s(&["--token-file="]), "must not be empty"),
    ] {
        let err = parse_args(&args, no_env).unwrap_err();
        assert!(err.contains(expected), "{args:?} -> {err}");
    }
}

#[test]
fn rejects_invalid_tool_filters_and_numeric_limits() {
    for (args, expected) in [
        (s(&["--disable-tools"]), "missing value for --disable-tools"),
        (
            s(&["--disable-tools= , "]),
            "--disable-tools value must not be empty",
        ),
        (s(&["--tools=,"]), "--tools value must not be empty"),
        (s(&["--tools=bogus"]), "unknown tool group"),
        (
            s(&["--disable-tools=missing"]),
            "unknown tool in --disable-tools",
        ),
        (s(&["--max-connections=0"]), "at least 1"),
        (s(&["--max-connections=abc"]), "integer >= 1"),
        (s(&["--max-body-bytes=512"]), "at least 1024"),
        (s(&["--auth-rate-limit=-1"]), "non-negative integer"),
        (s(&["--request-timeout-secs=x"]), "non-negative integer"),
    ] {
        let err = parse_args(&args, no_env).unwrap_err();
        assert!(err.contains(expected), "{args:?} -> {err}");
    }
    assert!(parse_args(&[], |k| {
        (k == "FFM_MCP_HTTP_MAX_CONNECTIONS").then(|| "0".to_owned())
    })
    .is_err());
    drop(parse_process_args());
}

#[test]
fn rejects_invalid_env_limits() {
    for (var, val) in [
        ("FFM_MCP_HTTP_MAX_BODY_BYTES", "500"),
        ("FFM_MCP_HTTP_AUTH_RATE_LIMIT", "bad"),
        ("FFM_MCP_REQUEST_TIMEOUT_SECS", "bad"),
    ] {
        assert!(
            parse_args(&[], |k| (k == var).then(|| val.to_owned())).is_err(),
            "{var}={val}"
        );
    }
}
