//! Bearer authentication, CORS preflight, health endpoint, and `rmcp` routing.

use std::{convert::Infallible, fmt::Display};

use bytes::Bytes;
use http::{header, HeaderMap, HeaderName, HeaderValue, Method, Request, Response, StatusCode};
use http_body_util::{combinators::BoxBody, BodyExt, Full};
use hyper::body::Body;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use rmcp::ServerHandler;
use subtle::ConstantTimeEq;
use tokio_util::sync::CancellationToken;

use crate::cli::HttpConfig;

const EXPOSE_HEADERS: &str = "Mcp-Session-Id, Mcp-Protocol-Version";
const ALLOW_METHODS: &str = "GET, POST, DELETE, OPTIONS";
const ALLOW_HEADERS: &str =
    "Authorization, Content-Type, Accept, Mcp-Session-Id, Mcp-Protocol-Version, Last-Event-ID";

/// Immutable middleware configuration shared across HTTP requests.
#[derive(Debug, Clone)]
pub struct HttpState {
    pub path: String,
    pub token: Option<String>,
    pub allowed_origins: Vec<String>,
    pub tool_count: usize,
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
    cfg.allowed_origins.clone_from(&config.allowed_origins);
    cfg
}

/// Constant-time check for `Authorization: Bearer <token>`.
#[must_use]
pub fn verify_bearer(headers: &HeaderMap, expected: &str) -> bool {
    let Some(raw) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    let Some((scheme, token)) = raw.trim().split_once(' ') else {
        return false;
    };
    let actual = token.trim();
    scheme.eq_ignore_ascii_case("Bearer")
        && !actual.is_empty()
        && bool::from(actual.as_bytes().ct_eq(expected.as_bytes()))
}

/// Whether `origin` matches an allowlisted origin entry (`*` or case-insensitive).
#[must_use]
pub fn origin_allowed(allowed: &[String], origin: &str) -> bool {
    allowed
        .iter()
        .any(|entry| entry == "*" || entry.eq_ignore_ascii_case(origin))
}

/// Route `/health`, CORS preflight, Bearer auth, and `rmcp` Streamable HTTP requests.
pub async fn handle_request<S, B>(
    service: &StreamableHttpService<S, LocalSessionManager>,
    state: &HttpState,
    request: Request<B>,
) -> Response<BoxBody<Bytes, Infallible>>
where
    S: ServerHandler + Send + Sync + 'static,
    B: Body + Send + 'static,
    B::Error: Display,
{
    let origin = header_str(request.headers(), &header::ORIGIN).map(str::to_owned);
    if request.method() == Method::GET && path_matches(request.uri().path(), "/health") {
        let mut resp = health_response(state.tool_count);
        apply_cors(&mut resp, origin.as_deref(), &state.allowed_origins);
        return resp;
    }
    if !path_matches(request.uri().path(), &state.path) {
        return json_response(StatusCode::NOT_FOUND, r#"{"error":"not_found"}"#);
    }
    // `rmcp` checks origins only when an allowlist is configured.
    if origin
        .as_deref()
        .is_some_and(|value| !origin_allowed(&state.allowed_origins, value))
    {
        return json_response(StatusCode::FORBIDDEN, r#"{"error":"origin_not_allowed"}"#);
    }
    if request.method() == Method::OPTIONS {
        return handle_preflight(origin.as_deref(), &state.allowed_origins);
    }
    if let Some(expected) = state.token.as_deref() {
        if !verify_bearer(request.headers(), expected) {
            return unauthorized_response();
        }
    }
    let mut resp = service.handle(request).await;
    apply_cors(&mut resp, origin.as_deref(), &state.allowed_origins);
    resp
}

fn handle_preflight(
    origin: Option<&str>,
    allowed: &[String],
) -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = empty_response(StatusCode::NO_CONTENT);
    let headers = resp.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(ALLOW_METHODS),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static(ALLOW_HEADERS),
    );
    apply_cors(&mut resp, origin, allowed);
    resp
}

fn health_response(tool_count: usize) -> Response<BoxBody<Bytes, Infallible>> {
    let body = format!(r#"{{"status":"ok","server":"ffm-mcp","tools":{tool_count}}}"#);
    json_response(StatusCode::OK, &body)
}

fn unauthorized_response() -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = json_response(StatusCode::UNAUTHORIZED, r#"{"error":"unauthorized"}"#);
    resp.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static(r#"Bearer realm="ffm-mcp""#),
    );
    resp
}

fn apply_cors(
    resp: &mut Response<BoxBody<Bytes, Infallible>>,
    origin: Option<&str>,
    allowed: &[String],
) {
    let Some(header_val) = origin
        .filter(|o| origin_allowed(allowed, o))
        .and_then(|o| HeaderValue::from_str(o).ok())
    else {
        return;
    };
    let headers = resp.headers_mut();
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, header_val);
    headers.insert(
        header::ACCESS_CONTROL_EXPOSE_HEADERS,
        HeaderValue::from_static(EXPOSE_HEADERS),
    );
    headers.insert(header::VARY, HeaderValue::from_static("Origin"));
}

fn path_matches(uri_path: &str, configured: &str) -> bool {
    let trimmed = uri_path.trim_end_matches('/');
    let normalized = if trimmed.is_empty() { "/" } else { trimmed };
    normalized == configured
}

fn header_str<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn empty_response(status: StatusCode) -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = Response::new(Full::new(Bytes::new()).boxed());
    *resp.status_mut() = status;
    resp
}

fn json_response(status: StatusCode, body: &str) -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = Response::new(Full::new(Bytes::from(body.to_owned())).boxed());
    *resp.status_mut() = status;
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    resp
}
