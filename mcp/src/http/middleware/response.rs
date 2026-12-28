//! CORS headers, error responses, body-size checks, and `/health` JSON responses.

use std::convert::Infallible;

use bytes::Bytes;
use http::{header, HeaderMap, HeaderName, HeaderValue, Response, StatusCode};
use http_body_util::{combinators::BoxBody, BodyExt, Full};

use super::origin_allowed;
use crate::telemetry::MetricsSnapshot;

const EXPOSE_HEADERS: &str = "Mcp-Session-Id, Mcp-Protocol-Version";
const ALLOW_METHODS: &str = "GET, POST, DELETE, OPTIONS";
const ALLOW_HEADERS: &str =
    "Authorization, Content-Type, Accept, Mcp-Session-Id, Mcp-Protocol-Version, Last-Event-ID";

pub(super) fn handle_preflight(
    origin: Option<&str>,
    allowed: &[String],
) -> Response<BoxBody<Bytes, Infallible>> {
    if origin.is_some_and(|value| !origin_allowed(allowed, value)) {
        return json_response(StatusCode::FORBIDDEN, r#"{"error":"origin_not_allowed"}"#);
    }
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

pub(super) fn health_response(
    tool_count: usize,
    root_ok: bool,
    metrics: MetricsSnapshot,
) -> Response<BoxBody<Bytes, Infallible>> {
    let status = if root_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    let status_label = if root_ok { "ok" } else { "degraded" };
    let payload = serde_json::json!({
        "status": status_label,
        "server": "ffm-mcp",
        "version": env!("CARGO_PKG_VERSION"),
        "tools": tool_count,
        "root_ok": root_ok,
        "uptime_secs": metrics.uptime_secs,
        "in_flight": metrics.in_flight,
        "tool_calls_total": metrics.tool_calls_total,
        "tool_errors_total": metrics.tool_errors_total,
        "rate_limited_total": metrics.rate_limited_total,
        "rejected_connections": metrics.rejected_connections,
    });
    let body = serde_json::to_string(&payload).unwrap_or_default();
    json_response(status, &body)
}

pub(super) fn unauthorized_response() -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = json_response(StatusCode::UNAUTHORIZED, r#"{"error":"unauthorized"}"#);
    resp.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static(r#"Bearer realm="ffm-mcp""#),
    );
    resp
}

pub(super) fn rate_limited_response(retry_after_secs: u64) -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = json_response(
        StatusCode::TOO_MANY_REQUESTS,
        r#"{"error":"too_many_requests"}"#,
    );
    resp.headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(retry_after_secs));
    resp
}

pub(super) fn payload_too_large_response() -> Response<BoxBody<Bytes, Infallible>> {
    json_response(
        StatusCode::PAYLOAD_TOO_LARGE,
        r#"{"error":"payload_too_large"}"#,
    )
}

pub(super) fn content_length(headers: &HeaderMap) -> Option<usize> {
    let raw = header_str(headers, &header::CONTENT_LENGTH)?;
    let parsed: u64 = raw.trim().parse().ok()?;
    Some(usize::try_from(parsed).unwrap_or(usize::MAX))
}

pub(super) fn apply_cors(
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

pub(super) fn path_matches(uri_path: &str, configured: &str) -> bool {
    let trimmed = uri_path.trim_end_matches('/');
    let normalized = if trimmed.is_empty() { "/" } else { trimmed };
    normalized == configured
}

pub(super) fn header_str<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn empty_response(status: StatusCode) -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = Response::new(Full::new(Bytes::new()).boxed());
    *resp.status_mut() = status;
    resp
}

pub(super) fn json_response(
    status: StatusCode,
    body: &str,
) -> Response<BoxBody<Bytes, Infallible>> {
    let mut resp = Response::new(Full::new(Bytes::from(body.to_owned())).boxed());
    *resp.status_mut() = status;
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    resp
}
