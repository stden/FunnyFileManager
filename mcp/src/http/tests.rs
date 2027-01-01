use std::net::SocketAddr;

use bytes::Bytes;
use http::{header, HeaderMap, Method, Request, StatusCode};
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use serde_json::Value;
use tempfile::TempDir;
use tokio::net::TcpStream;
use tokio::task::JoinHandle;

use super::*;
use crate::{FfmServer, KdbxAccess, WriteAccess};

#[path = "tests/accept_errors.rs"]
mod accept_errors;
#[path = "tests/endpoints.rs"]
mod endpoints;
#[path = "tests/hardening.rs"]
mod hardening;
#[path = "tests/limits.rs"]
mod limits;
#[path = "tests/middleware.rs"]
mod middleware_tests;
#[path = "tests/stalled_body.rs"]
mod stalled_body;

pub(super) struct TestServer {
    pub addr: SocketAddr,
    pub cancel: CancellationToken,
    pub task: JoinHandle<io::Result<()>>,
    pub _dir: TempDir,
}

impl TestServer {
    pub(super) async fn start(
        stateless: bool,
        token: Option<&str>,
        allowed_origins: Vec<&str>,
    ) -> Self {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("hello.txt"), "world").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let config = HttpConfig {
            addr,
            token: token.map(str::to_owned),
            allowed_origins: allowed_origins.into_iter().map(str::to_owned).collect(),
            stateless,
            ..HttpConfig::default()
        };
        let root = dir.path().canonicalize().expect("canonicalize temp dir");
        let server = FfmServer::with_config(root, WriteAccess::ReadWrite, KdbxAccess::Disabled);
        let cancel = CancellationToken::new();
        let shutdown = cancel.clone();
        let task =
            tokio::spawn(async move { serve_listener(server, config, listener, shutdown).await });
        Self {
            addr,
            cancel,
            task,
            _dir: dir,
        }
    }

    pub(super) async fn stop(self) {
        self.cancel.cancel();
        self.task.await.unwrap().unwrap();
    }
}

pub(super) async fn send(
    addr: SocketAddr,
    method: Method,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (StatusCode, HeaderMap, String) {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (mut sender, conn) = http1::handshake(TokioIo::new(stream)).await.unwrap();
    tokio::spawn(async move {
        drop(conn.await);
    });
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, addr.to_string());
    for (name, val) in headers {
        builder = builder.header(*name, *val);
    }
    let req = builder
        .body(Full::new(Bytes::from(body.to_owned())))
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    let status = resp.status();
    let resp_headers = resp.headers().clone();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        resp_headers,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

fn root_http_config(addr: SocketAddr) -> HttpConfig {
    HttpConfig {
        addr,
        path: "/".to_owned(),
        token: None,
        allowed_hosts: vec![],
        allowed_origins: vec![],
        stateless: true,
        ..HttpConfig::default()
    }
}

#[tokio::test]
async fn root_configured_path_matches_repeated_slashes_and_logs_bad_http() {
    use tokio::io::AsyncWriteExt as _;
    use tracing::instrument::WithSubscriber as _;

    let dir = TempDir::new().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let config = root_http_config(addr);
    let cancel = CancellationToken::new();
    let server = FfmServer::with_config(
        dir.path().canonicalize().unwrap(),
        WriteAccess::ReadWrite,
        KdbxAccess::Disabled,
    );
    let sub = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_test_writer()
        .finish();
    let shutdown = cancel.clone();
    let task = tokio::spawn(
        async move { serve_listener(server, config, listener, shutdown).await }
            .with_subscriber(sub),
    );
    assert_eq!(
        send(addr, Method::OPTIONS, "///", &[], "").await.0,
        StatusCode::NO_CONTENT
    );
    let mut raw = TcpStream::connect(addr).await.unwrap();
    raw.write_all(b"NOT_HTTP\r\n\r\n").await.unwrap();
    drop(raw);
    cancel.cancel();
    task.await.unwrap().unwrap();
}

pub(super) fn decode_rpc_json(body: &str) -> Value {
    if let Some(data_line) = body
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(str::trim)
        .find(|payload| !payload.is_empty())
    {
        serde_json::from_str(data_line).unwrap()
    } else {
        serde_json::from_str(body).unwrap()
    }
}
