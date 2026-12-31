//! Streamable HTTP transport server for remote MCP clients (`ChatGPT`, Claude.ai, Grok).

mod body;
mod connection;
mod middleware;
mod rate_limit;

use std::fmt;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use connection::{dispatch_accepted, drain_tasks};
#[cfg(test)]
use connection::{spawn_connection, McpHttpService};
#[cfg(test)]
use middleware::dispatch_bounded_body;
#[cfg(test)]
use middleware::handle_request;
use middleware::{build_rmcp_config, HttpState};
use rate_limit::AuthRateLimiter;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpService,
};
use rmcp::ServerHandler;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::telemetry::ServerMetrics;
use crate::{cli::HttpConfig, TOOL_NAMES};

/// Runtime hooks passed from `FfmServer` into the HTTP transport.
#[derive(Clone)]
pub struct HttpDeps {
    pub tool_count: usize,
    pub metrics: Arc<ServerMetrics>,
    pub root_check: Arc<dyn Fn() -> bool + Send + Sync>,
}

impl fmt::Debug for HttpDeps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpDeps")
            .field("tool_count", &self.tool_count)
            .finish_non_exhaustive()
    }
}

impl Default for HttpDeps {
    fn default() -> Self {
        Self {
            tool_count: TOOL_NAMES.len(),
            metrics: Arc::new(ServerMetrics::new()),
            root_check: Arc::new(|| true),
        }
    }
}

/// Bind [`HttpConfig::addr`] and serve Streamable HTTP MCP with live server metrics until `shutdown`.
pub async fn serve_with_deps<S>(
    server: S,
    config: HttpConfig,
    deps: HttpDeps,
    shutdown: CancellationToken,
) -> io::Result<()>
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
        max_connections = config.limits.max_connections,
        max_body_bytes = config.limits.max_body_bytes,
        "ffm-mcp HTTP server listening"
    );
    serve_listener_with_deps(server, config, deps, listener, shutdown).await
}

/// Build a [`CancellationToken`] triggered on `Ctrl-C` / `SIGINT` (and `SIGTERM` on Unix).
#[cfg(unix)]
#[must_use]
pub fn shutdown_on_signal() -> CancellationToken {
    let term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok();
    shutdown_after(wait_for_unix_signal(tokio::signal::ctrl_c(), term))
}

#[cfg(not(unix))]
#[must_use]
pub fn shutdown_on_signal() -> CancellationToken {
    shutdown_after(tokio::signal::ctrl_c())
}

#[cfg(unix)]
async fn wait_for_unix_signal<F>(ctrl_c: F, term: Option<tokio::signal::unix::Signal>)
where
    F: std::future::Future<Output = io::Result<()>> + Send,
{
    if let Some(mut sigterm) = term {
        tokio::select! {
            _ = ctrl_c => {}
            _ = sigterm.recv() => {}
        }
    } else {
        drop(ctrl_c.await);
    }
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

#[cfg(test)]
pub async fn serve<S>(server: S, config: HttpConfig, shutdown: CancellationToken) -> io::Result<()>
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    serve_with_deps(server, config, HttpDeps::default(), shutdown).await
}

#[cfg(test)]
pub async fn serve_listener<S>(
    server: S,
    config: HttpConfig,
    listener: TcpListener,
    shutdown: CancellationToken,
) -> io::Result<()>
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    serve_listener_with_deps(server, config, HttpDeps::default(), listener, shutdown).await
}

/// Accept connections on an already-bound `listener` with explicit telemetry hooks until `shutdown`.
pub async fn serve_listener_with_deps<S>(
    server: S,
    config: HttpConfig,
    deps: HttpDeps,
    listener: TcpListener,
    shutdown: CancellationToken,
) -> io::Result<()>
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    let drain_timeout = Duration::from_secs(config.limits.drain_timeout_secs);
    let semaphore = Arc::new(Semaphore::new(config.limits.max_connections.max(1)));
    let rmcp_config = build_rmcp_config(&config, shutdown.child_token());
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        rmcp_config,
    );
    let state = build_http_state(config, deps);
    let mut tasks = JoinSet::new();

    loop {
        while tasks.try_join_next().is_some() {}
        tokio::select! {
            () = shutdown.cancelled() => break,
            accepted = listener.accept() => match accepted {
                Ok((stream, peer)) => {
                    dispatch_accepted(&mut tasks, &semaphore, &service, &state, &shutdown, drain_timeout, stream, peer.ip());
                }
                Err(err) => warn!(error = %err, "transient HTTP accept error"),
            }
        }
    }
    drain_tasks(&mut tasks, drain_timeout).await;
    Ok(())
}

fn build_http_state(config: HttpConfig, deps: HttpDeps) -> Arc<HttpState> {
    Arc::new(HttpState {
        path: config.path,
        token: config.token,
        allowed_origins: config.allowed_origins,
        tool_count: deps.tool_count,
        max_body_bytes: config.limits.max_body_bytes,
        rate_limiter: Arc::new(AuthRateLimiter::new(config.limits.auth_rate_limit_per_min)),
        metrics: deps.metrics,
        root_check: deps.root_check,
    })
}

#[cfg(test)]
mod tests;
