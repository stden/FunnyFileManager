//! Integration tests for `ffm-mcp` CLI flags and Streamable HTTP transport.

use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http::{header, Method, Request, StatusCode};
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use serde_json::{json, Value};
use tempfile::TempDir;
use tokio::net::TcpStream;

struct ChildGuard(Option<Child>);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            drop(child.kill());
            drop(child.wait());
        }
    }
}

fn free_addr() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr")
}

fn build_request(
    addr: SocketAddr,
    method: Method,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Result<Request<Full<Bytes>>, String> {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, addr.to_string());
    for (name, val) in headers {
        builder = builder.header(*name, *val);
    }
    builder
        .body(Full::new(Bytes::from(body.to_owned())))
        .map_err(|e| e.to_string())
}

async fn send(
    addr: SocketAddr,
    method: Method,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Result<(StatusCode, String), String> {
    let stream = TcpStream::connect(addr).await.map_err(|e| e.to_string())?;
    let (mut sender, conn) = http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|e| e.to_string())?;
    tokio::spawn(async move {
        drop(conn.await);
    });
    let req = build_request(addr, method, path, headers, body)?;
    let resp = sender.send_request(req).await.map_err(|e| e.to_string())?;
    let status = resp.status();
    let bytes = resp
        .into_body()
        .collect()
        .await
        .map_err(|e| e.to_string())?
        .to_bytes();
    Ok((
        status,
        String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())?,
    ))
}

async fn wait_for_health(addr: SocketAddr) -> Value {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok((StatusCode::OK, body)) = send(addr, Method::GET, "/health", &[], "").await {
            return serde_json::from_str(&body).expect("health json");
        }
        assert!(Instant::now() < deadline, "ffm-mcp HTTP did not start");
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

fn spawn_http_server(addr: SocketAddr, root: &Path, token: &str) -> ChildGuard {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ffm-mcp"));
    cmd.args(["--http", &addr.to_string(), "--token", token, "--stateless"])
        .env("FFM_MCP_ROOT", root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(not(unix))]
    // `stop_cleanly` terminates the child with `Child::kill()` on non-Unix, which
    // can truncate an open `.profraw` and abort `llvm-profdata merge` under Windows coverage.
    cmd.env_remove("LLVM_PROFILE_FILE");
    let child = cmd.spawn().expect("spawn ffm-mcp --http");
    ChildGuard(Some(child))
}

#[cfg(unix)]
fn stop_with_signal(mut child: Child, sig: rustix::process::Signal, label: &str) {
    let pid = rustix::process::Pid::from_child(&child);
    rustix::process::kill_process(pid, sig).expect("send shutdown signal");
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = child.try_wait().expect("wait for clean exit") {
            assert!(status.success(), "expected clean exit on {label}: {status}");
            break;
        }
        if Instant::now() >= deadline {
            child.kill().expect("terminate unresponsive child");
            drop(child.wait());
            panic!("ffm-mcp failed to stop on {label}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn stop_cleanly(child: Child) {
    #[cfg(unix)]
    stop_with_signal(child, rustix::process::Signal::INT, "SIGINT");
    #[cfg(not(unix))]
    {
        let mut child = child;
        child.kill().expect("kill");
        drop(child.wait());
    }
}

#[path = "http_transport/cli.rs"]
mod cli;

#[tokio::test]
async fn binary_serves_http_with_bearer_auth_and_stops_on_signal() {
    let dir = TempDir::new().expect("tempdir");
    let addr = free_addr();
    let mut guard = spawn_http_server(addr, dir.path(), "integ-secret");
    assert_eq!(wait_for_health(addr).await["status"], "ok");

    let (unauth, _) = send(addr, Method::POST, "/mcp", &[], "{}").await.unwrap();
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let init = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": { "name": "chatgpt", "version": "1.0" }
        }
    });
    let hdrs = [
        ("Authorization", "Bearer integ-secret"),
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
    ];
    let (st, body) = send(addr, Method::POST, "/mcp", &hdrs, &init.to_string())
        .await
        .unwrap();
    assert_eq!(st, StatusCode::OK);
    let rpc: Value = serde_json::from_str(&body).expect("init response");
    assert!(rpc["result"]["capabilities"]["tools"].is_object());

    stop_cleanly(guard.0.take().expect("child still running"));
}

#[cfg(unix)]
#[tokio::test]
async fn binary_stops_cleanly_on_sigterm() {
    let dir = TempDir::new().expect("tempdir");
    let addr = free_addr();
    let mut guard = spawn_http_server(addr, dir.path(), "term-secret");
    assert_eq!(wait_for_health(addr).await["status"], "ok");
    stop_with_signal(
        guard.0.take().expect("child still running"),
        rustix::process::Signal::TERM,
        "SIGTERM",
    );
}
