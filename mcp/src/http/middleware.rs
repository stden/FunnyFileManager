//! Bearer authentication, per-IP rate limiting, body caps, CORS preflight,
//! rich `/health`, and `rmcp` routing.

use std::convert::Infallible;
use std::fmt::{self, Display};
use std::net::IpAddr;
use std::sync::Arc;

use bytes::Bytes;
use http::{header, Method, Request, Response, StatusCode};
use http_body_util::combinators::BoxBody;
use hyper::body::Body;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use rmcp::ServerHandler;
use tokio_util::sync::CancellationToken;

use crate::cli::HttpConfig;
use crate::telemetry::ServerMetrics;

use super::rate_limit::AuthRateLimiter;

mod auth;
mod response;
use auth::check_auth;
#[cfg(test)]
pub(super) use auth::dispatch_bounded_body;
#[cfg(not(test))]
use auth::dispatch_bounded_body;
use response::{
    apply_cors, content_length, handle_preflight, header_str, health_response, json_response,
    path_matches, payload_too_large_response,
};

/// Immutable middleware configuration and telemetry hooks shared across HTTP requests.
#[derive(Clone)]
pub struct HttpState {
    pub path: String,
    pub token: Option<String>,
    pub allowed_origins: Vec<String>,
    pub tool_count: usize,
    pub max_body_bytes: usize,
    pub rate_limiter: Arc<AuthRateLimiter>,
    pub metrics: Arc<ServerMetrics>,
    pub root_check: Arc<dyn Fn() -> bool + Send + Sync>,
}

impl fmt::Debug for HttpState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpState")
            .field("path", &self.path)
            .field("tool_count", &self.tool_count)
            .field("max_body_bytes", &self.max_body_bytes)
            .finish_non_exhaustive()
    }
}

/// Build `rmcp` Streamable HTTP configuration from [`HttpConfig`].
pub fn build_rmcp_config(
    config: &HttpConfig,
    cancel: CancellationToken,
) -> StreamableHttpServerConfig {
    let mut cfg = StreamableHttpServerConfig::default();
    cfg.cancellation_token = cancel;
    if config.stateless {
        cfg.legacy_session_mode = false;
        cfg.json_response = true;
    }
    let mut hosts = cfg.allowed_hosts;
    for candidate in [config.addr.ip().to_string(), config.addr.to_string()]
        .into_iter()
        .chain(config.allowed_hosts.iter().cloned())
    {
        if !hosts.contains(&candidate) {
            hosts.push(candidate);
        }
    }
    cfg.allowed_hosts = hosts;
    cfg.allowed_origins = config
        .allowed_origins
        .iter()
        .filter(|origin| origin.as_str() != "*")
        .cloned()
        .collect();
    cfg
}

/// Whether `origin` matches an allowlisted origin entry (`*` or case-insensitive).
#[must_use]
pub fn origin_allowed(allowed: &[String], origin: &str) -> bool {
    allowed
        .iter()
        .any(|entry| entry == "*" || entry.eq_ignore_ascii_case(origin))
}

/// Route `/health`, CORS preflight, Bearer auth, body limits, and `rmcp` Streamable HTTP requests.
pub async fn handle_request<S, B>(
    service: &StreamableHttpService<S, LocalSessionManager>,
    state: &HttpState,
    peer_ip: IpAddr,
    request: Request<B>,
) -> Response<BoxBody<Bytes, Infallible>>
where
    S: ServerHandler + Send + Sync + 'static,
    B: Body + Send + 'static,
    B::Error: Display,
{
    let origin = header_str(request.headers(), &header::ORIGIN).map(str::to_owned);
    if request.method() == Method::GET && path_matches(request.uri().path(), "/health") {
        let mut resp = health_response(
            state.tool_count,
            (state.root_check)(),
            state.metrics.snapshot(),
        );
        apply_cors(&mut resp, origin.as_deref(), &state.allowed_origins);
        return resp;
    }
    let mut resp = route_mcp_request(service, state, peer_ip, origin.as_deref(), request).await;
    apply_cors(&mut resp, origin.as_deref(), &state.allowed_origins);
    resp
}

async fn route_mcp_request<S, B>(
    service: &StreamableHttpService<S, LocalSessionManager>,
    state: &HttpState,
    peer_ip: IpAddr,
    origin: Option<&str>,
    request: Request<B>,
) -> Response<BoxBody<Bytes, Infallible>>
where
    S: ServerHandler + Send + Sync + 'static,
    B: Body + Send + 'static,
    B::Error: Display,
{
    if !path_matches(request.uri().path(), &state.path) {
        return json_response(StatusCode::NOT_FOUND, r#"{"error":"not_found"}"#);
    }
    if request.method() == Method::OPTIONS {
        return handle_preflight(origin, &state.allowed_origins);
    }
    if origin.is_some_and(|value| !origin_allowed(&state.allowed_origins, value)) {
        return json_response(StatusCode::FORBIDDEN, r#"{"error":"origin_not_allowed"}"#);
    }
    if let Some(rejection) = check_auth(state, peer_ip, request.headers()) {
        return rejection;
    }
    if content_length(request.headers()).is_some_and(|len| len > state.max_body_bytes) {
        return payload_too_large_response();
    }
    dispatch_bounded_body(service, state.max_body_bytes, request).await
}
