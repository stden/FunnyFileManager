use serde_json::json;
use tracing::instrument::WithSubscriber as _;

use super::*;

#[tokio::test]
async fn health_and_unknown_path_respond() {
    let srv = TestServer::start(false, Some("secret-123"), vec!["https://chatgpt.com"]).await;
    let origin = [("Origin", "https://chatgpt.com")];
    let (status, hdrs, body) = send(srv.addr, Method::GET, "/health", &origin, "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        hdrs.get("access-control-allow-origin").unwrap(),
        "https://chatgpt.com"
    );
    let parsed: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(parsed["server"], "ffm-mcp");
    assert_eq!(parsed["tools"], TOOL_NAMES.len());

    let (st_404, _, _) = send(srv.addr, Method::GET, "/unknown", &[], "").await;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    srv.stop().await;
}

#[tokio::test]
async fn bearer_auth_enforces_token() {
    let srv = TestServer::start(false, Some("secret-123"), vec![]).await;
    for bad in [
        None,
        Some("Bearer"),
        Some("Basic abc"),
        Some("Bearer wrong"),
    ] {
        let auth: Vec<_> = bad.into_iter().map(|v| ("Authorization", v)).collect();
        let (st, rh, _) = send(srv.addr, Method::POST, "/mcp", &auth, "{}").await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
        assert_eq!(
            rh.get("www-authenticate").unwrap(),
            r#"Bearer realm="ffm-mcp""#
        );
    }
    srv.stop().await;
}

#[tokio::test]
async fn cors_preflight_enforces_allowed_origins() {
    let srv = TestServer::start(false, None, vec!["https://chatgpt.com"]).await;
    let origin = [("Origin", "https://chatgpt.com")];
    let (st, rh, _) = send(srv.addr, Method::OPTIONS, "/mcp/", &origin, "").await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(
        rh.get("access-control-allow-origin").unwrap(),
        "https://chatgpt.com"
    );
    let bad = [("Origin", "https://evil.test")];
    let (st_403, _, _) = send(srv.addr, Method::OPTIONS, "/mcp", &bad, "").await;
    assert_eq!(st_403, StatusCode::FORBIDDEN);
    let (post_403, _, _) = send(srv.addr, Method::POST, "/mcp", &bad, "{}").await;
    assert_eq!(post_403, StatusCode::FORBIDDEN);
    srv.stop().await;

    let closed = TestServer::start(false, None, vec![]).await;
    let (empty_403, _, _) = send(closed.addr, Method::POST, "/mcp", &origin, "{}").await;
    assert_eq!(empty_403, StatusCode::FORBIDDEN);
    closed.stop().await;
}

#[tokio::test]
async fn malformed_http_and_shutdown_helper_do_not_stall_server() {
    use tokio::io::AsyncWriteExt as _;
    let token = shutdown_after(std::future::ready(()));
    token.cancelled().await;
    let srv = TestServer::start(true, None, vec![]).await;
    let mut raw = TcpStream::connect(srv.addr).await.unwrap();
    raw.write_all(b"NOT_HTTP\r\n\r\n").await.unwrap();
    drop(raw);
    let (st, _, _) = send(srv.addr, Method::GET, "/health", &[], "").await;
    assert_eq!(st, StatusCode::OK);
    srv.stop().await;
}

async fn init_stateful_session(addr: SocketAddr, token: &str) -> String {
    let auth = format!("Bearer {token}");
    let hdrs = [
        ("Authorization", auth.as_str()),
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
    ];
    let init = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": { "name": "test", "version": "1.0" }
        }
    });
    let (st, rh, _) = send(addr, Method::POST, "/mcp", &hdrs, &init.to_string()).await;
    assert_eq!(st, StatusCode::OK);
    let sid = rh
        .get("mcp-session-id")
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let sess = [hdrs[0], hdrs[1], hdrs[2], ("Mcp-Session-Id", sid.as_str())];
    let notif = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    let (st, _, _) = send(addr, Method::POST, "/mcp", &sess, &notif.to_string()).await;
    assert_eq!(st, StatusCode::ACCEPTED);
    sid
}

#[tokio::test]
async fn stateful_session_lists_and_calls_tools() {
    let srv = TestServer::start(false, Some("tok"), vec![]).await;
    let sid = init_stateful_session(srv.addr, "tok").await;
    let sess = [
        ("Authorization", "Bearer tok"),
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
        ("Mcp-Session-Id", sid.as_str()),
    ];
    let list = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}});
    let (st, _, body) = send(srv.addr, Method::POST, "/mcp", &sess, &list.to_string()).await;
    assert_eq!(st, StatusCode::OK);
    let response = decode_rpc_json(&body);
    let tools = response["result"]["tools"].as_array();
    assert!(tools.is_some_and(|tools| !tools.is_empty()), "{response}");

    let call = json!({
        "jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": { "name": "list_directory", "arguments": { "path": "." } }
    });
    let (st, _, body) = send(srv.addr, Method::POST, "/mcp", &sess, &call.to_string()).await;
    assert_eq!(st, StatusCode::OK);
    let response = decode_rpc_json(&body);
    let text = response["result"]["content"][0]["text"].as_str();
    assert!(
        text.is_some_and(|text| text.contains("hello.txt")),
        "{response}"
    );
    srv.stop().await;
}

#[tokio::test]
async fn serve_binds_ephemeral_port_and_cancels() {
    let dir = TempDir::new().unwrap();
    let config = HttpConfig {
        addr: "127.0.0.1:0".parse().unwrap(),
        allowed_hosts: vec!["chat.openai.com".to_owned()],
        allowed_origins: vec!["*".to_owned()],
        stateless: true,
        ..HttpConfig::default()
    };
    let cancel = CancellationToken::new();
    let server = FfmServer::with_config(
        dir.path().to_path_buf(),
        WriteAccess::ReadWrite,
        KdbxAccess::Disabled,
    );
    let subscriber = tracing_subscriber::fmt().with_test_writer().finish();
    let task = tokio::spawn({
        let cancel = cancel.clone();
        async move { serve(server, config, cancel).await }.with_subscriber(subscriber)
    });
    tokio::task::yield_now().await;
    cancel.cancel();
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn stateless_mode_returns_json_response() {
    let srv = TestServer::start(true, None, vec!["*"]).await;
    let hdrs = [
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
        ("Origin", "https://any.example"),
    ];
    let init = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": { "name": "grok", "version": "1.0" }
        }
    });
    let (st, rh, body) = send(srv.addr, Method::POST, "/mcp", &hdrs, &init.to_string()).await;
    assert_eq!(st, StatusCode::OK);
    let ct = rh.get("content-type").unwrap().to_str().unwrap();
    assert!(ct.contains("application/json"));
    let rpc = decode_rpc_json(&body);
    assert_eq!(rpc["result"]["serverInfo"]["name"], "ffm-mcp");
    assert!(rpc["result"]["capabilities"]["tools"].is_object());
    assert!(rpc["result"]["protocolVersion"].as_str().is_some());
    srv.stop().await;
}
