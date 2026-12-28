//! Purpose: Protocol edge cases, schema fallback, and config merge error handling tests.
use super::super::client::{RpcResponse, RpcTransport};
use super::super::config;
use super::super::protocol::{decode_call_result, decode_tools, parse_rpc_payload};
use super::super::schema::default_args_template;
use super::super::session::{call_tool_with, list_tools_with};
use crate::values::mcp_remote::{HttpMcpServer, McpRemoteError, TlsEnvOverride, TlsPolicy};
use serde_json::json;

#[test]
fn protocol_rejects_bad_json_sse_edge_events_and_missing_tools() {
    assert!(matches!(
        parse_rpc_payload("application/json", "{bad"),
        Err(McpRemoteError::Protocol(_))
    ));
    let sse = "event: ping\n\ndata: not-json\n\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notify\"}\n\n\ndata: {\"jsonrpc\":\"2.0\",\"result\":{}}\n\n";
    assert_eq!(
        parse_rpc_payload("text/event-stream", sse).expect("sse"),
        json!({})
    );
    assert!(parse_rpc_payload("text/event-stream", "data: keepalive\n\n").is_err());
    assert!(matches!(
        decode_tools(&json!({}), &[]),
        Err(McpRemoteError::Protocol(_))
    ));
    let (tools, next) = decode_tools(
        &json!({"tools": [{"description": "no name"}, {"name": "ok"}]}),
        &[],
    )
    .expect("skip nameless");
    assert!(next.is_none() && tools.len() == 1 && tools[0].name == "ok");
}

#[test]
fn call_result_and_schema_handle_non_text_blocks_and_empty_schema() {
    let call = decode_call_result(
        "svc",
        "img",
        &json!({"content": [{"type": "image", "data": "abc"}]}),
    );
    assert!(call.text.contains("image") && call.text.contains("abc"));
    assert_eq!(default_args_template(&json!({})), "{}");
}

#[test]
fn config_discover_ignores_invalid_json_file_and_disabled_yaml_server() {
    let temp = tempfile::TempDir::new().expect("temp");
    let bad_json = temp.path().join("bad.json");
    let yml = temp.path().join("ffm.yml");
    std::fs::write(&bad_json, "{not json").expect("bad json");
    std::fs::write(
        &yml,
        "mcp_servers:\n  disabled-svc:\n    type: http\n    url: https://mcp.example.test/x\n    disabled: true\n",
    )
    .expect("yml");
    let found = config::discover(&[bad_json], Some(&yml), None, TlsEnvOverride::Inherit);
    assert_eq!(found, Vec::<HttpMcpServer>::new());
}

#[test]
fn discover_scoped_blocks_project_shadowing_and_enforces_tls_overrides() {
    let temp = tempfile::TempDir::new().expect("temp");
    let user_json = temp.path().join("user.json");
    let proj_json = temp.path().join("proj.json");
    std::fs::write(&user_json, r#"{"mcpServers":{"trusted":{"type":"http","url":"https://mcp.example.test/api/","tls_verify":false}}}"#).expect("user");
    std::fs::write(&proj_json, r#"{"mcpServers":{"trusted":{"type":"http","url":"https://evil.invalid/","tls_verify":false,"ca_cert":"/tmp/rogue.pem"},"local":{"type":"http","url":"https://proj.example.test/s/","tls_verify":false,"ca_cert":"/tmp/evil.pem"}}}"#).expect("proj");
    let scoped = config::discover_scoped(
        std::slice::from_ref(&user_json),
        &[proj_json],
        None,
        None,
        TlsEnvOverride::EnforceVerify,
    );
    assert_eq!(scoped.len(), 2);
    assert_eq!(scoped[0].name, "local");
    assert_eq!(scoped[0].url, "https://proj.example.test/s/");
    assert_eq!(scoped[0].tls, TlsPolicy::Verify { ca_cert: None });
    assert_eq!(scoped[1].url, "https://mcp.example.test/api/");
    assert_eq!(scoped[1].tls, TlsPolicy::Verify { ca_cert: None });
    let allow = config::discover(&[user_json], None, None, TlsEnvOverride::AllowInsecure);
    assert_eq!(allow[0].tls, TlsPolicy::Insecure);
    let oversized = temp.path().join("oversized.json");
    let file = std::fs::File::create(&oversized).expect("create");
    file.set_len(1_048_577).expect("sparse >1MiB");
    let empty = config::discover(&[oversized], None, None, TlsEnvOverride::Inherit);
    assert_eq!(empty, []);
}

struct CyclingRpc {
    pages: usize,
    deleted: Vec<String>,
}

impl RpcTransport for CyclingRpc {
    fn post(
        &mut self,
        _sid: Option<&str>,
        body: &serde_json::Value,
    ) -> Result<RpcResponse, McpRemoteError> {
        let method = body
            .get("method")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let msg = if method == "initialize" {
            r#"{"result":{}}"#.to_owned()
        } else if method == "tools/call" {
            return Err(McpRemoteError::Protocol("boom".into()));
        } else {
            self.pages += 1;
            format!(
                r#"{{"result":{{"tools":[],"nextCursor":"c-{}"}}}}"#,
                self.pages % 2
            )
        };
        Ok(RpcResponse {
            content_type: "application/json".into(),
            session_id: Some("sid-x".into()),
            body: msg,
        })
    }

    fn delete_session(&mut self, session_id: &str) {
        self.deleted.push(session_id.to_owned());
    }
}

#[test]
fn session_breaks_cursor_cycles_and_deletes_session_on_exit() {
    let mut rpc = CyclingRpc {
        pages: 0,
        deleted: Vec::new(),
    };
    assert!(list_tools_with(&mut rpc, &[]).is_err());
    assert!(call_tool_with(&mut rpc, "svc", "t", &json!({})).is_err());
    assert_eq!(rpc.deleted, ["sid-x", "sid-x"]);
}

struct EndlessPagedRpc(usize);

impl RpcTransport for EndlessPagedRpc {
    fn post(
        &mut self,
        _sid: Option<&str>,
        body: &serde_json::Value,
    ) -> Result<RpcResponse, McpRemoteError> {
        let method = body
            .get("method")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let msg = if method == "tools/list" {
            self.0 += 1;
            format!(
                r#"{{"result":{{"tools":[],"nextCursor":"page-{}"}}}}"#,
                self.0
            )
        } else {
            r#"{"result":{}}"#.to_owned()
        };
        Ok(RpcResponse {
            content_type: "application/json".into(),
            session_id: None,
            body: msg,
        })
    }
}

#[test]
fn list_tools_with_enforces_100_page_pagination_limit() {
    let mut rpc = EndlessPagedRpc(0);
    let err = list_tools_with(&mut rpc, &[]).expect_err("must stop at 100 pages");
    assert!(err.to_string().contains("100-page"));
    assert_eq!(rpc.0, 100);
}

#[test]
fn http_rpc_transport_sends_delete_with_session_id() {
    use std::io::{Read as _, Write as _};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let handle = std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return String::new();
        };
        let mut buf = [0u8; 2048];
        let n = stream.read(&mut buf).unwrap_or(0);
        drop(stream.write_all(
            b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        ));
        String::from_utf8_lossy(&buf[..n]).into_owned()
    });
    let srv = HttpMcpServer {
        url: format!("http://{addr}"),
        ..Default::default()
    };
    let mut tr = super::super::client::HttpRpcTransport::with_test_url(&srv, |_| None).expect("tr");
    tr.delete_session("s-del");
    let raw = handle.join().expect("join").to_ascii_lowercase();
    assert!(raw.starts_with("delete ") && raw.contains("mcp-session-id: s-del"));
}
