//! Purpose: Verify HTTP hardening (413 body cap, 429 rate limit, 503 connection cap, `/health` metrics, graceful drain).

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::json;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use super::*;
use crate::cli::HttpLimits;

async fn start_custom(
    token: Option<&str>,
    limits: HttpLimits,
    root_ok: Arc<AtomicBool>,
) -> (
    SocketAddr,
    FfmServer,
    CancellationToken,
    JoinHandle<io::Result<()>>,
    TempDir,
) {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("hello.txt"), "world").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let config = HttpConfig {
        addr,
        token: token.map(str::to_owned),
        limits,
        stateless: true,
        ..HttpConfig::default()
    };
    let root = dir.path().canonicalize().unwrap();
    let server = FfmServer::with_config(root, WriteAccess::ReadWrite, KdbxAccess::Disabled);
    let deps = HttpDeps {
        tool_count: server.tool_count(),
        metrics: Arc::clone(server.metrics()),
        root_check: Arc::new(move || root_ok.load(Ordering::Relaxed)),
    };
    let cancel = CancellationToken::new();
    let shutdown = cancel.clone();
    let srv_clone = server.clone();
    let task = tokio::spawn(async move {
        serve_listener_with_deps(srv_clone, config, deps, listener, shutdown).await
    });
    (addr, server, cancel, task, dir)
}

#[tokio::test]
async fn payload_too_large_rejects_oversized_content_length_and_body() {
    let limits = HttpLimits {
        max_body_bytes: 64,
        ..HttpLimits::default()
    };
    let (addr, _srv, cancel, task, _dir) =
        start_custom(None, limits, Arc::new(AtomicBool::new(true))).await;

    let big = "x".repeat(200);
    let hdrs = [("Content-Type", "application/json")];
    let (st, _, body) = send(addr, Method::POST, "/mcp", &hdrs, &big).await;
    assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(body.contains("payload_too_large"));

    // Stream without Content-Length using Transfer-Encoding: chunked so Limited enforces the cap.
    let mut raw = TcpStream::connect(addr).await.unwrap();
    let payload = format!(
        "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n64\r\n{}\r\n0\r\n\r\n",
        "a".repeat(100)
    );
    raw.write_all(payload.as_bytes()).await.unwrap();
    let mut reply = String::new();
    raw.read_to_string(&mut reply).await.unwrap();
    assert!(reply.contains("413 Payload Too Large"), "{reply}");

    cancel.cancel();
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn auth_rate_limit_blocks_after_threshold() {
    let limits = HttpLimits {
        auth_rate_limit_per_min: 2,
        ..HttpLimits::default()
    };
    let root_ok = Arc::new(AtomicBool::new(true));
    let (addr, _server, cancel, task, _dir) = start_custom(Some("secret"), limits, root_ok).await;

    for _ in 0..2 {
        let (st, _, _) = send(
            addr,
            Method::POST,
            "/mcp",
            &[("Authorization", "Bearer bad")],
            "{}",
        )
        .await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let (st_429, hdrs, _) = send(
        addr,
        Method::POST,
        "/mcp",
        &[("Authorization", "Bearer bad")],
        "{}",
    )
    .await;
    assert_eq!(st_429, StatusCode::TOO_MANY_REQUESTS);
    assert!(hdrs.get("retry-after").is_some());

    cancel.cancel();
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn health_tracks_metrics_and_degrades_on_root_loss() {
    let root_ok = Arc::new(AtomicBool::new(true));
    let (addr, server, cancel, task, _dir) =
        start_custom(None, HttpLimits::default(), Arc::clone(&root_ok)).await;

    server
        .metrics()
        .record_outcome(crate::telemetry::CallOutcome::Ok);
    let (hst, _, hbody) = send(addr, Method::GET, "/health", &[], "").await;
    assert_eq!(hst, StatusCode::OK);
    let health: Value = serde_json::from_str(&hbody).unwrap();
    assert_eq!(health["status"], "ok");
    assert_eq!(health["root_ok"], true);
    assert_eq!(health["tool_calls_total"], 1);

    root_ok.store(false, Ordering::Relaxed);
    let (dst, _, dbody) = send(addr, Method::GET, "/health", &[], "").await;
    assert_eq!(dst, StatusCode::SERVICE_UNAVAILABLE);
    let degraded: Value = serde_json::from_str(&dbody).unwrap();
    assert_eq!(degraded["status"], "degraded");
    assert_eq!(degraded["root_ok"], false);

    cancel.cancel();
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn connection_cap_returns_503_and_health_records_real_tool_call() {
    let limits = HttpLimits {
        max_connections: 1,
        drain_timeout_secs: 1,
        ..HttpLimits::default()
    };
    let (addr, _srv, cancel, task, _dir) =
        start_custom(None, limits, Arc::new(AtomicBool::new(true))).await;

    let held = TcpStream::connect(addr).await.unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut second = TcpStream::connect(addr).await.unwrap();
    let req = format!("GET /health HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    drop(second.write_all(req.as_bytes()).await);
    let mut busy_reply = String::new();
    second.read_to_string(&mut busy_reply).await.unwrap();
    assert!(
        busy_reply.contains("503 Service Unavailable"),
        "{busy_reply}"
    );
    drop(held);
    tokio::time::sleep(Duration::from_millis(30)).await;

    verify_http_tool_call_and_health(addr).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
}

async fn verify_http_tool_call_and_health(addr: SocketAddr) {
    let hdrs = [
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
        ("Connection", "close"),
    ];
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#;
    assert_eq!(
        send(addr, Method::POST, "/mcp", &hdrs, init).await.0,
        StatusCode::OK
    );
    tokio::time::sleep(Duration::from_millis(30)).await;
    let call = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_directory","arguments":{"path":"."}}}"#;
    let (cst, _, cbody) = send(addr, Method::POST, "/mcp", &hdrs, call).await;
    assert_eq!(cst, StatusCode::OK);
    assert!(cbody.contains("hello.txt"), "{cbody}");
    tokio::time::sleep(Duration::from_millis(30)).await;
    let (hst, _, hbody) = send(addr, Method::GET, "/health", &[("Connection", "close")], "").await;
    assert_eq!(hst, StatusCode::OK);
    let health: Value = serde_json::from_str(&hbody).unwrap();
    assert_eq!(
        (
            health["rejected_connections"].clone(),
            health["tool_calls_total"].clone()
        ),
        (json!(1), json!(1))
    );
}
