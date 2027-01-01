//! Purpose: Per-connection HTTP/1.1 serving, concurrency-cap 503 rejection, and shutdown draining.

use std::io;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use hyper::{server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpService,
};
use rmcp::ServerHandler;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};

use super::body::Paced;
use super::middleware::{handle_request, HttpState};

pub(super) type McpHttpService<S> = StreamableHttpService<S, LocalSessionManager>;

/// How long a client may pause between two pieces of a request body. A client
/// that vanished without closing its socket sends no event at all, so only a
/// deadline can release its connection.
const BODY_SILENCE: Duration = Duration::from_secs(30);
/// How long a client may take to send its request headers.
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(30);

const BUSY_RESPONSE: &[u8] = b"HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nRetry-After: 1\r\nContent-Length: 29\r\nConnection: close\r\n\r\n{\"error\":\"too_many_requests\"}";

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper bundling accept-loop state for one connection"
)]
pub(super) fn dispatch_accepted<S>(
    tasks: &mut JoinSet<()>,
    semaphore: &Arc<Semaphore>,
    service: &McpHttpService<S>,
    state: &Arc<HttpState>,
    shutdown: &CancellationToken,
    drain_timeout: Duration,
    mut stream: TcpStream,
    peer_ip: IpAddr,
) where
    S: ServerHandler + Send + Sync + 'static,
{
    let Ok(permit) = Arc::clone(semaphore).try_acquire_owned() else {
        state.metrics.record_rejected_connection();
        warn!(peer = %peer_ip, "HTTP connection limit reached; rejecting with 503");
        tokio::spawn(async move {
            drop(stream.write_all(BUSY_RESPONSE).await);
            drop(stream.shutdown().await);
        });
        return;
    };
    let svc = service.clone();
    let st = Arc::clone(state);
    let shut = shutdown.child_token();
    tasks.spawn(async move {
        let _permit = permit;
        serve_connection(stream, peer_ip, svc, st, shut, drain_timeout).await;
    });
}

#[cfg(test)]
pub(super) fn spawn_connection<S, I>(
    stream: I,
    service: McpHttpService<S>,
    state: Arc<HttpState>,
    shutdown: CancellationToken,
) where
    S: ServerHandler + Send + Sync + 'static,
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    tokio::spawn(serve_connection(
        stream,
        IpAddr::from([127, 0, 0, 1]),
        service,
        state,
        shutdown,
        Duration::from_secs(1),
    ));
}

async fn serve_connection<S, I>(
    stream: I,
    peer_ip: IpAddr,
    service: McpHttpService<S>,
    state: Arc<HttpState>,
    shutdown: CancellationToken,
    drain_timeout: Duration,
) where
    S: ServerHandler + Send + Sync + 'static,
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let handler = service_fn(move |req| {
        let service = service.clone();
        let state = Arc::clone(&state);
        let req = req.map(|body| Paced::new(body, BODY_SILENCE));
        async move { Ok::<_, io::Error>(handle_request(&service, &state, peer_ip, req).await) }
    });
    let conn = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_READ_TIMEOUT)
        .serve_connection(TokioIo::new(stream), handler);
    tokio::pin!(conn);
    tokio::select! {
        res = &mut conn => {
            if let Err(err) = res {
                debug!(error = %err, "HTTP connection closed with error");
            }
        }
        () = shutdown.cancelled() => {
            conn.as_mut().graceful_shutdown();
            drop(tokio::time::timeout(drain_timeout, &mut conn).await);
        }
    }
}

pub(super) async fn drain_tasks(tasks: &mut JoinSet<()>, drain_timeout: Duration) {
    drop(
        tokio::time::timeout(drain_timeout, async {
            while tasks.join_next().await.is_some() {}
        })
        .await,
    );
    tasks.abort_all();
    while tasks.join_next().await.is_some() {}
}
