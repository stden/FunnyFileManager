//! Purpose: Bearer verification, per-IP rate limiting, and bounded POST body dispatch.

use std::convert::Infallible;
use std::fmt::Display;
use std::net::IpAddr;
use std::time::Instant;

use bytes::Bytes;
use http::{header, HeaderMap, Method, Request, Response, StatusCode};
use http_body_util::{combinators::BoxBody, BodyExt, Full, LengthLimitError, Limited};
use hyper::body::Body;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpService,
};
use rmcp::ServerHandler;
use subtle::ConstantTimeEq;

use super::response::{
    json_response, payload_too_large_response, rate_limited_response, unauthorized_response,
};
use super::HttpState;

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

pub(super) fn check_auth(
    state: &HttpState,
    peer_ip: IpAddr,
    headers: &HeaderMap,
) -> Option<Response<BoxBody<Bytes, Infallible>>> {
    let expected = state.token.as_deref()?;
    let now = Instant::now();
    if let Some(retry_after) = state.rate_limiter.check_blocked(peer_ip, now) {
        state.metrics.record_rate_limited();
        return Some(rate_limited_response(retry_after));
    }
    if verify_bearer(headers, expected) {
        state.rate_limiter.record_success(peer_ip);
        None
    } else {
        state.rate_limiter.record_failure(peer_ip, now);
        Some(unauthorized_response())
    }
}

pub(in crate::http) async fn dispatch_bounded_body<S, B>(
    service: &StreamableHttpService<S, LocalSessionManager>,
    max_body_bytes: usize,
    request: Request<B>,
) -> Response<BoxBody<Bytes, Infallible>>
where
    S: ServerHandler + Send + Sync + 'static,
    B: Body + Send + 'static,
    B::Error: Display,
{
    if request.method() != Method::POST {
        return service.handle(request).await;
    }
    let (parts, body) = request.into_parts();
    let wrapped = body.map_err(|err| std::io::Error::other(err.to_string()));
    match Limited::new(wrapped, max_body_bytes).collect().await {
        Ok(collected) => {
            let bounded = Request::from_parts(parts, Full::new(collected.to_bytes()));
            service.handle(bounded).await
        }
        Err(err) if err.downcast_ref::<LengthLimitError>().is_some() => {
            payload_too_large_response()
        }
        Err(_) => json_response(StatusCode::BAD_REQUEST, r#"{"error":"invalid_body"}"#),
    }
}
