//! Streamable HTTP transport server for remote MCP clients (`ChatGPT`, Claude.ai, Grok).

mod body;
mod middleware;

use std::{io, sync::Arc, time::Duration};

use hyper::{server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use middleware::{build_rmcp_config, handle_request, HttpState};
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpService,
};
use rmcp::ServerHandler;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
#[cfg(test)]
use tokio::net::TcpStream;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info};

use crate::{cli::HttpConfig, TOOL_NAMES};

/// How long a client may pause between two pieces of a request body. A client
/// that vanished without closing its socket sends no event at all, so only a
/// deadline can release its connection.
const BODY_SILENCE: Duration = Duration::from_secs(30);
/// How long a client may take to send its request headers.
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(30);

type McpHttpService<S> = StreamableHttpService<S, LocalSessionManager>;

/// Bind [`HttpConfig::addr`] and serve Streamable HTTP MCP until `shutdown` fires.
pub async fn serve<S>(server: S, config: HttpConfig, shutdown: CancellationToken) -> io::Result<()>
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    let listener = TcpListener::bind(config.addr).await?;
    let local_addr = listener.local_addr()?;
    info!(
        addr = %local_addr,
        path = %config.path,
        stateless = config.stateless,
        auth = config.token.is_some(),
        "ffm-mcp HTTP server listening"
    );
    serve_listener(server, config, listener, shutdown).await
}

/// Build a [`CancellationToken`] triggered on `Ctrl-C` / `SIGINT`.
#[must_use]
pub fn shutdown_on_signal() -> CancellationToken {
    shutdown_after(tokio::signal::ctrl_c())
}

fn shutdown_after(signal: impl std::future::Future + Send + 'static) -> CancellationToken {
    let token = CancellationToken::new();
    let on_signal = token.clone();
    tokio::spawn(async move {
        signal.await;
        on_signal.cancel();
    });
    token
}

/// Accept connections on an already-bound `listener` until `shutdown` fires.
pub async fn serve_listener<S>(
    server: S,
    config: HttpConfig,
    listener: TcpListener,
    shutdown: CancellationToken,
) -> io::Result<()>
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    let rmcp_config = build_rmcp_config(&config, shutdown.child_token());
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        rmcp_config,
    );
    let state = Arc::new(HttpState {
        path: config.path,
        token: config.token,
        allowed_origins: config.allowed_origins,
        tool_count: TOOL_NAMES.len(),
    });

    loop {
        tokio::select! {
            () = shutdown.cancelled() => break,
            accepted = listener.accept() => {
                let (stream, _) = accepted?;
                spawn_connection(stream, service.clone(), Arc::clone(&state), shutdown.child_token());
            }
        }
    }
    Ok(())
}

fn spawn_connection<S, I>(
    stream: I,
    service: McpHttpService<S>,
    state: Arc<HttpState>,
    shutdown: CancellationToken,
) where
    S: ServerHandler + Send + Sync + 'static,
    I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let handler = service_fn(move |req| {
            let service = service.clone();
            let state = Arc::clone(&state);
            let req = req.map(|body| body::Paced::new(body, BODY_SILENCE));
            async move { Ok::<_, io::Error>(handle_request(&service, &state, req).await) }
        });
        let conn = http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(HEADER_READ_TIMEOUT)
            .serve_connection(TokioIo::new(stream), handler);
        tokio::select! {
            res = conn => {
                if let Err(err) = res {
                    debug!(error = %err, "HTTP connection closed with error");
                }
            }
            () = shutdown.cancelled() => {}
        }
    });
}

#[cfg(test)]
mod tests;
