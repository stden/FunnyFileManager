//! Purpose: BDD steps covering `ffm-mcp` CLI flags, tool-catalog filtering,
//! JSON logging, and read-only server enforcement.

use crate::world::McpWorld;
use cucumber::{given, then, when};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[given(expr = "server CLI arguments {string}")]
async fn given_cli_args(w: &mut McpWorld, args: String) {
    for part in args.split_whitespace() {
        w.extra_args.push(part.to_owned());
    }
}

#[given(expr = "server environment variable {string} is {string}")]
async fn given_env_var(w: &mut McpWorld, name: String, value: String) {
    w.extra_env.push((name, value));
}

#[when(expr = "I run ffm-mcp with arguments {string}")]
async fn when_run_cli(w: &mut McpWorld, args: String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ffm-mcp"))
        .args(args.split_whitespace())
        .stdin(Stdio::null())
        .output()
        .expect("run ffm-mcp cli");
    w.cli_exit_code = out.status.code();
    w.cli_stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    w.cli_stderr = String::from_utf8_lossy(&out.stderr).into_owned();
}

#[when("I start an EOF stdio session listing tools and logs")]
async fn when_stdio_list_tools(w: &mut McpWorld) {
    let root = w.temp_path();
    let mut cmd = configure_stdio_cmd(&root, &w.extra_args, &w.extra_env);
    let mut child = cmd.spawn().expect("spawn ffm-mcp stdio");
    let mut stdin = child.stdin.take().expect("child stdin");
    write_list_requests(&mut stdin);
    drop(stdin);
    let out = child.wait_with_output().expect("wait ffm-mcp stdio");
    w.server_exit = Some(out.status);
    w.cli_exit_code = out.status.code();
    w.cli_stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    w.cli_stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    w.tools_list = extract_tool_names(&w.cli_stdout);
}

fn configure_stdio_cmd(root: &Path, args: &[String], envs: &[(String, String)]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ffm-mcp"));
    cmd.args(args)
        .env("FFM_MCP_ROOT", root)
        .env("HOME", root)
        .env("USERPROFILE", root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd
}

fn write_list_requests(stdin: &mut impl Write) {
    let payloads = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2024-11-05", "capabilities": {},
            "clientInfo": {"name": "bdd-cli", "version": "0.1"}
        }}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    ];
    for item in payloads {
        writeln!(stdin, "{item}").expect("write stdio jsonrpc");
    }
    stdin.flush().expect("flush stdio jsonrpc");
}

fn extract_tool_names(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|msg| msg.get("id") == Some(&json!(2)))
        .and_then(|msg| msg["result"]["tools"].as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| entry["name"].as_str().map(str::to_owned))
        .collect()
}

#[then(expr = "CLI exit status should be {int}")]
async fn then_cli_exit(w: &mut McpWorld, expected: i32) {
    assert_eq!(w.cli_exit_code, Some(expected), "stderr: {}", w.cli_stderr);
}

#[then("CLI exit status should be non-zero")]
async fn then_cli_nonzero(w: &mut McpWorld) {
    assert_ne!(w.cli_exit_code, Some(0), "expected non-zero exit");
}

#[then(expr = "CLI stdout should contain {string}")]
async fn then_cli_stdout_contains(w: &mut McpWorld, expected: String) {
    assert!(w.cli_stdout.contains(&expected), "stdout: {}", w.cli_stdout);
}

#[then(expr = "CLI stderr should contain {string}")]
async fn then_cli_stderr_contains(w: &mut McpWorld, expected: String) {
    assert!(w.cli_stderr.contains(&expected), "stderr: {}", w.cli_stderr);
}

#[then("stderr should contain valid JSON log lines")]
async fn then_stderr_json(w: &mut McpWorld) {
    let lines: Vec<&str> = w
        .cli_stderr
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert!(!lines.is_empty(), "expected non-empty stderr JSON logs");
    for line in lines {
        let parsed: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("invalid JSON log line {line}: {e}"));
        assert!(parsed.is_object(), "expected JSON object log line");
    }
}

#[then(expr = "the exposed tool list should contain {string}")]
async fn then_tools_contain(w: &mut McpWorld, expected: String) {
    assert!(
        w.tools_list.iter().any(|name| name == &expected),
        "missing tool '{expected}' in tool list"
    );
}

#[then(expr = "the exposed tool list should not contain {string}")]
async fn then_tools_exclude(w: &mut McpWorld, unexpected: String) {
    assert!(
        w.tools_list.iter().all(|name| name != &unexpected),
        "unexpected tool '{unexpected}' still present"
    );
}
