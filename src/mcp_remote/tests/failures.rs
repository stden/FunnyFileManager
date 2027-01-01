//! Purpose: Surface tool-reported errors and refuse malformed session identifiers.

use super::*;

#[test]
fn a_tool_reported_error_keeps_its_text_and_is_marked_as_an_error() {
    let reply = json!({"isError": true, "content": [{"type": "text", "text": "no such row"}]});
    let call = decode_call_result("svc", "query", &reply);
    assert_eq!(call.outcome, McpCallOutcome::Error);
    assert_eq!(call.text, "no such row");
}

#[test]
fn ending_a_malformed_session_sends_no_request() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("nonblocking");
    let server = HttpMcpServer {
        url: format!("http://{}", listener.local_addr().expect("addr")),
        ..HttpMcpServer::default()
    };
    let mut transport = HttpRpcTransport::with_test_url(&server, |_| None).expect("transport");
    transport.delete_session("bad\nid");
    assert_eq!(
        listener.accept().expect_err("no connection").kind(),
        std::io::ErrorKind::WouldBlock
    );
}
