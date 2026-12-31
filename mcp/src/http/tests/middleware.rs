//! Purpose: Verify HTTP debug summaries, non-POST forwarding, and body stream error handling.

use std::pin::Pin;
use std::task::{Context, Poll};

use hyper::body::{Body, Frame};

use super::*;

struct FailingBody;

impl Body for FailingBody {
    type Data = Bytes;
    type Error = &'static str;

    fn poll_frame(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        Poll::Ready(Some(Err("broken frame")))
    }
}

#[tokio::test]
async fn debug_formatting_and_non_post_route_work() {
    let srv = TestServer::start(true, None, vec![]).await;
    let (st, _, _) = send(srv.addr, Method::GET, "/mcp", &[], "").await;
    assert_ne!(st, StatusCode::NOT_FOUND);
    srv.stop().await;

    let deps = HttpDeps::default();
    assert!(format!("{deps:?}").contains("HttpDeps"));
    let state = build_http_state(HttpConfig::default(), deps);
    assert!(format!("{state:?}").contains("HttpState"));
}

#[tokio::test]
async fn invalid_body_stream_returns_bad_request() {
    let dir = TempDir::new().unwrap();
    let ffm = FfmServer::with_config(
        dir.path().to_path_buf(),
        WriteAccess::ReadWrite,
        KdbxAccess::Disabled,
    );
    let svc = StreamableHttpService::new(
        move || Ok(ffm.clone()),
        Arc::new(LocalSessionManager::default()),
        build_rmcp_config(&HttpConfig::default(), CancellationToken::new()),
    );
    let req = Request::builder()
        .method(Method::POST)
        .uri("/mcp")
        .body(FailingBody)
        .unwrap();
    let resp = dispatch_bounded_body(&svc, 1024, req).await;
    drop(svc);
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    assert!(std::str::from_utf8(&bytes)
        .unwrap()
        .contains("invalid_body"));
}

#[cfg(unix)]
#[tokio::test]
async fn unix_signal_waiter_handles_missing_and_present_sigterm() {
    use tokio::signal::unix::{signal, SignalKind};

    wait_for_unix_signal(std::future::ready(Ok(())), None).await;
    let usr1 = signal(SignalKind::user_defined1()).expect("register SIGUSR1");
    wait_for_unix_signal(std::future::ready(Ok(())), Some(usr1)).await;
}
