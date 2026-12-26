//! Validate transport argument handling and startup failures in the executable.

use super::*;

#[test]
fn cli_help_version_and_validation_errors() {
    let bin = env!("CARGO_BIN_EXE_ffm-mcp");
    let help = Command::new(bin)
        .arg("--help")
        .output()
        .expect("run --help");
    assert!(help.status.success());
    let stdout = String::from_utf8(help.stdout).expect("utf8");
    for needle in ["--http", "--token", "ChatGPT", "Claude", "Grok"] {
        assert!(stdout.contains(needle), "missing {needle}: {stdout}");
    }
    let version = Command::new(bin)
        .arg("--version")
        .output()
        .expect("run --version");
    assert!(version.status.success());
    assert!(String::from_utf8(version.stdout)
        .expect("utf8")
        .starts_with("ffm-mcp "));
    assert!(!Command::new(bin)
        .arg("--bogus")
        .output()
        .unwrap()
        .status
        .success());
    let insecure = Command::new(bin)
        .args(["--http", "0.0.0.0:8765"])
        .output()
        .unwrap();
    assert!(!insecure.status.success());
}

#[test]
fn http_start_reports_an_occupied_port() {
    let dir = TempDir::new().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let result = Command::new(env!("CARGO_BIN_EXE_ffm-mcp"))
        .args(["--http", &address])
        .env("FFM_MCP_ROOT", dir.path())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("AddrInUse"));
}

#[test]
fn startup_refuses_a_missing_server_root() {
    let root = TempDir::new().unwrap();
    let missing_root = root.path().join("missing-server-root");
    let result = Command::new(env!("CARGO_BIN_EXE_ffm-mcp"))
        .env("FFM_MCP_ROOT", missing_root)
        .output()
        .unwrap();

    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("cannot resolve FFM_MCP_ROOT"), "{stderr}");
    assert!(stderr.contains("missing-server-root"), "{stderr}");
}
