//! Purpose: A client silent inside a request body does not keep its connection forever.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tempfile::TempDir;
use tokio::io::{duplex, AsyncReadExt, AsyncWriteExt, DuplexStream};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use super::super::{
    build_rmcp_config, spawn_connection, HttpConfig, HttpState, LocalSessionManager,
    StreamableHttpService,
};
use crate::FfmServer;

/// Virtual time: the paused clock jumps to the next timer whenever every task
/// is idle, so the hour passes at once. The connection stays in memory, since
/// the clock would not wait for events of a real socket.
const HOUR: Duration = Duration::from_secs(3600);

fn connect(root: PathBuf) -> DuplexStream {
    let config = HttpConfig {
        addr: "127.0.0.1:0".parse().unwrap(),
        path: "/mcp".to_owned(),
        token: None,
        allowed_hosts: vec![],
        allowed_origins: vec![],
        stateless: true,
    };
    let service = StreamableHttpService::new(
        move || Ok(FfmServer::with_config(root.clone(), false, false)),
        Arc::new(LocalSessionManager::default()),
        build_rmcp_config(&config, CancellationToken::new()),
    );
    let state = HttpState {
        path: config.path,
        token: config.token,
        allowed_origins: config.allowed_origins,
        tool_count: 1,
    };
    let (client, stream) = duplex(4096);
    spawn_connection(stream, service, Arc::new(state), CancellationToken::new());
    client
}

async fn closed_by_server(sent: &str) -> bool {
    let root = TempDir::new().unwrap();
    let mut client = connect(root.path().to_path_buf());
    client.write_all(sent.as_bytes()).await.unwrap();

    let mut received = Vec::new();
    timeout(HOUR, client.read_to_end(&mut received))
        .await
        .is_ok()
}

#[tokio::test(start_paused = true)]
async fn a_client_that_stops_inside_the_body_is_disconnected() {
    let request = "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
        Accept: application/json, text/event-stream\r\nContent-Length: 100\r\n\r\n{";
    assert!(
        closed_by_server(request).await,
        "still connected after an hour"
    );
}
