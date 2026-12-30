//! Purpose: Foreign origins are refused, and headers have a deadline.

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;

fn service() -> (McpHttpService<FfmServer>, Arc<HttpState>) {
    let config = HttpConfig {
        addr: "127.0.0.1:0".parse().unwrap(),
        path: "/mcp".to_owned(),
        token: None,
        allowed_hosts: vec![],
        allowed_origins: vec![],
        stateless: true,
    };
    let rmcp_config = build_rmcp_config(&config, CancellationToken::new());
    let server = FfmServer::with_config(std::env::temp_dir(), true, false);
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        rmcp_config,
    );
    let state = HttpState {
        path: config.path,
        token: None,
        allowed_origins: vec![],
        tool_count: 1,
    };
    (service, Arc::new(state))
}

fn post<B>(origin: Option<&str>, body: B) -> Request<B> {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri("/mcp")
        .header(header::HOST, "127.0.0.1")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream");
    if let Some(origin) = origin {
        builder = builder.header(header::ORIGIN, origin);
    }
    builder.body(body).unwrap()
}

#[tokio::test]
async fn a_foreign_origin_never_reaches_the_protocol_handler() {
    let (service, state) = service();
    let list = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#;
    let request = post(Some("https://evil.test"), Full::new(Bytes::from(list)));
    let response = handle_request(&service, &state, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test(start_paused = true)]
async fn a_client_that_never_finishes_its_headers_is_disconnected() {
    let (service, state) = service();
    let (mut client, server) = tokio::io::duplex(4096);
    spawn_connection(server, service, state, CancellationToken::new());
    client
        .write_all(b"POST /mcp HTTP/1.1\r\nHost: 127")
        .await
        .unwrap();
    let mut answer = Vec::new();
    // Virtual time: an hour passes at once if nothing else is scheduled.
    let closed =
        tokio::time::timeout(Duration::from_secs(3600), client.read_to_end(&mut answer)).await;
    assert!(closed.is_ok(), "the half-sent request is still held open");
}
