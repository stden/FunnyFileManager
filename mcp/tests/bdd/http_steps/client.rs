//! Purpose: Hyper HTTP/1.1 client and child-process guard for MCP HTTP BDD steps.

use bytes::Bytes;
use http::{header, Method, Request};
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use serde_json::json;
use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

#[derive(Debug)]
pub struct HttpServerGuard {
    child: Option<Child>,
    pub addr: SocketAddr,
}

impl HttpServerGuard {
    pub fn take_child(&mut self) -> Option<Child> {
        self.child.take()
    }
}

impl Drop for HttpServerGuard {
    fn drop(&mut self) {
        if let Some(mut proc) = self.child.take() {
            drop(proc.kill());
            drop(proc.wait());
        }
    }
}

pub fn reserve_port() -> SocketAddr {
    let sock = TcpListener::bind("127.0.0.1:0").expect("bind loopback port");
    sock.local_addr().expect("read bound addr")
}

pub fn parse_method(name: &str) -> Method {
    Method::from_bytes(name.as_bytes()).expect("valid HTTP method")
}

fn build_http_request(
    addr: SocketAddr,
    method: Method,
    path: &str,
    headers: &[(&str, &str)],
    payload: &str,
) -> Result<Request<Full<Bytes>>, String> {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, addr.to_string());
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    req.body(Full::new(Bytes::from(payload.to_owned())))
        .map_err(|e| e.to_string())
}

pub async fn exchange(
    addr: SocketAddr,
    method: Method,
    path: &str,
    headers: &[(&str, &str)],
    payload: &str,
) -> Result<(u16, Option<String>, String), String> {
    let conn_stream = TcpStream::connect(addr).await.map_err(|e| e.to_string())?;
    let (mut sender, driver) = http1::handshake(TokioIo::new(conn_stream))
        .await
        .map_err(|e| e.to_string())?;
    tokio::spawn(async move {
        drop(driver.await);
    });
    let built = build_http_request(addr, method, path, headers, payload)?;
    let resp = sender
        .send_request(built)
        .await
        .map_err(|e| e.to_string())?;
    let code = resp.status().as_u16();
    let session = resp
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let bytes = resp
        .into_body()
        .collect()
        .await
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes.to_bytes().to_vec()).map_err(|e| e.to_string())?;
    Ok((code, session, text))
}

fn rpc_init_body() -> String {
    json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-03-26", "capabilities": {},
        "clientInfo": {"name": "bdd-http", "version": "0.1"}
    }})
    .to_string()
}

pub async fn call_view_file(
    addr: SocketAddr,
    path: &str,
    token: &str,
    origin: &str,
    target_path: &str,
) -> Result<(u16, String), String> {
    let auth = format!("Bearer {token}");
    let mut hdrs = vec![
        ("Authorization", auth.as_str()),
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
    ];
    if !origin.is_empty() {
        hdrs.push(("Origin", origin));
    }
    let (code, sid, body) = exchange(addr, Method::POST, path, &hdrs, &rpc_init_body()).await?;
    if code != 200 {
        return Ok((code, body));
    }
    if let Some(sid_val) = sid.as_deref() {
        hdrs.push(("Mcp-Session-Id", sid_val));
    }
    let notif = json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string();
    drop(exchange(addr, Method::POST, path, &hdrs, &notif).await?);
    let call = json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": "view_file", "arguments": {"path": target_path}}
    })
    .to_string();
    let (call_code, _, call_body) = exchange(addr, Method::POST, path, &hdrs, &call).await?;
    Ok((call_code, call_body))
}

pub async fn await_ready(addr: SocketAddr) {
    let limit = Instant::now() + Duration::from_secs(10);
    while Instant::now() < limit {
        if let Ok((200, _, _)) = exchange(addr, Method::GET, "/health", &[], "").await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("HTTP server at {addr} never became healthy");
}

pub fn spawn_http(addr: SocketAddr, root: &Path, options: &str) -> HttpServerGuard {
    let root_text = root.display().to_string();
    let resolved: Vec<String> = options
        .split_whitespace()
        .map(|arg| arg.replace("${ROOT}", &root_text))
        .collect();
    let proc = Command::new(env!("CARGO_BIN_EXE_ffm-mcp"))
        .arg("--http")
        .arg(addr.to_string())
        .args(&resolved)
        .env("FFM_MCP_ROOT", root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ffm-mcp --http");
    HttpServerGuard {
        child: Some(proc),
        addr,
    }
}

#[cfg(unix)]
pub fn stop_http_child(mut proc: Child) {
    let pid = rustix::process::Pid::from_child(&proc);
    rustix::process::kill_process(pid, rustix::process::Signal::INT).expect("SIGINT HTTP server");
    let status = proc.wait().expect("wait HTTP exit");
    assert!(status.success(), "HTTP exit failed: {status}");
}

#[cfg(not(unix))]
pub fn stop_http_child(mut proc: Child) {
    proc.kill().expect("stop HTTP child");
    drop(proc.wait());
}
