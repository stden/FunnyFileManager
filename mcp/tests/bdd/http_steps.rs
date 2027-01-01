//! Purpose: BDD steps driving the real `ffm-mcp --http` Streamable HTTP transport.

#[path = "http_steps/client.rs"]
mod client;

pub use client::HttpServerGuard;

use crate::world::McpWorld;
use client::{
    await_ready, call_view_file, exchange, parse_method, reserve_port, spawn_http, stop_http_child,
};
use cucumber::{then, when};

#[when(expr = "I start the HTTP server with options {string}")]
async fn when_start_http(w: &mut McpWorld, options: String) {
    let addr = reserve_port();
    let guard = spawn_http(addr, &w.temp_path(), &options);
    await_ready(addr).await;
    w.http_server = Some(guard);
}

#[when(expr = "I send HTTP {word} to {string}")]
async fn when_http_plain(w: &mut McpWorld, method: String, path: String) {
    let addr = w.http_server.as_ref().expect("HTTP server running").addr;
    let (code, _, text) = exchange(addr, parse_method(&method), &path, &[], "")
        .await
        .expect("HTTP request succeeds");
    w.http_status = Some(code);
    w.http_body = text;
}

#[when(expr = "I send HTTP {word} to {string} with header {string} = {string} and body {string}")]
async fn when_http_with_header(
    w: &mut McpWorld,
    method: String,
    path: String,
    hdr_name: String,
    hdr_val: String,
    body: String,
) {
    let addr = w.http_server.as_ref().expect("HTTP server running").addr;
    let hdrs = [(hdr_name.as_str(), hdr_val.as_str())];
    let (code, _, text) = exchange(addr, parse_method(&method), &path, &hdrs, &body)
        .await
        .expect("HTTP request succeeds");
    w.http_status = Some(code);
    w.http_body = text;
}

#[when(expr = "I send HTTP {word} to {string} with body of {int} bytes and Bearer token {string}")]
async fn when_http_sized_body(
    w: &mut McpWorld,
    method: String,
    path: String,
    size: usize,
    token: String,
) {
    let addr = w.http_server.as_ref().expect("HTTP server running").addr;
    let auth = format!("Bearer {token}");
    let body = "x".repeat(size);
    let hdrs = [
        ("Authorization", auth.as_str()),
        ("Content-Type", "application/json"),
    ];
    let (code, _, text) = exchange(addr, parse_method(&method), &path, &hdrs, &body)
        .await
        .expect("HTTP request succeeds");
    w.http_status = Some(code);
    w.http_body = text;
}

#[when(
    expr = "I call HTTP MCP view_file for {string} on {string} with token {string} and origin {string}"
)]
async fn when_http_mcp_view(
    w: &mut McpWorld,
    file_name: String,
    path: String,
    token: String,
    origin: String,
) {
    let addr = w.http_server.as_ref().expect("HTTP server running").addr;
    let target = w.resolve(&file_name);
    let (code, text) = call_view_file(addr, &path, &token, &origin, &target)
        .await
        .expect("HTTP MCP call");
    w.http_status = Some(code);
    w.http_body = text;
}

#[when("I stop the HTTP server")]
async fn when_stop_http(w: &mut McpWorld) {
    let Some(mut guard) = w.http_server.take() else {
        return;
    };
    if let Some(proc) = guard.take_child() {
        stop_http_child(proc);
    }
}

#[then(expr = "the HTTP status should be {int}")]
async fn then_http_status(w: &mut McpWorld, expected: u16) {
    assert_eq!(w.http_status, Some(expected), "body: {}", w.http_body);
}

#[then(expr = "the HTTP body should contain {string}")]
async fn then_http_body_contains(w: &mut McpWorld, expected: String) {
    assert!(
        w.http_body.contains(&expected),
        "expected '{expected}' in HTTP body: {}",
        w.http_body
    );
}
