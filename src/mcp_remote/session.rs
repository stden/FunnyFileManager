//! Purpose: MCP initialize handshake, paginated `tools/list`, and `tools/call` orchestration.

use std::collections::HashSet;

use serde_json::Value;

use super::client::RpcTransport;
use super::protocol::{
    call_tool_body, decode_call_result, decode_tools, initialize_body, initialized_notification,
    list_tools_body, parse_rpc_payload,
};
use crate::values::mcp_remote::{McpCallResult, McpRemoteError, McpTool};

const MAX_TOOL_PAGES: usize = 100;

struct SessionGuard<'a> {
    transport: &'a mut dyn RpcTransport,
    session_id: Option<String>,
}

impl Drop for SessionGuard<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.session_id.as_deref() {
            self.transport.delete_session(id);
        }
    }
}

fn initialize_session(transport: &mut dyn RpcTransport) -> Result<Option<String>, McpRemoteError> {
    let init = transport.post(None, &initialize_body(1))?;
    let session_id = init.session_id.clone();
    drop(parse_rpc_payload(&init.content_type, &init.body)?);
    drop(transport.post(session_id.as_deref(), &initialized_notification()));
    Ok(session_id)
}

/// Handshake + paginated `tools/list` against an MCP endpoint.
pub fn list_tools_with(
    transport: &mut dyn RpcTransport,
    disabled_tools: &[String],
) -> Result<Vec<McpTool>, McpRemoteError> {
    let session_id = initialize_session(transport)?;
    let mut guard = SessionGuard {
        transport,
        session_id,
    };
    let (mut all, mut cursor, mut seen) = (Vec::new(), None, HashSet::new());
    for page in 0..MAX_TOOL_PAGES {
        let (batch, next) = fetch_tools_page(&mut guard, page, cursor.as_deref(), disabled_tools)?;
        all.extend(batch);
        let Some(token) = next else {
            all.sort_by(|a, b| a.name.cmp(&b.name));
            return Ok(all);
        };
        if !seen.insert(token.clone()) {
            return Err(McpRemoteError::Protocol(
                "MCP tools/list returned a repeated cursor".to_owned(),
            ));
        }
        cursor = Some(token);
    }
    Err(McpRemoteError::Protocol(
        "MCP tools/list exceeded 100-page limit".to_owned(),
    ))
}

fn fetch_tools_page(
    guard: &mut SessionGuard<'_>,
    page: usize,
    cursor: Option<&str>,
    disabled_tools: &[String],
) -> Result<(Vec<McpTool>, Option<String>), McpRemoteError> {
    let next_id = u64::try_from(page + 2).unwrap_or(u64::MAX);
    let resp = guard.transport.post(
        guard.session_id.as_deref(),
        &list_tools_body(next_id, cursor),
    )?;
    let result = parse_rpc_payload(&resp.content_type, &resp.body)?;
    decode_tools(&result, disabled_tools)
}

/// Handshake + `tools/call` against an MCP endpoint.
pub fn call_tool_with(
    transport: &mut dyn RpcTransport,
    server_name: &str,
    tool: &str,
    arguments: &Value,
) -> Result<McpCallResult, McpRemoteError> {
    let session_id = initialize_session(transport)?;
    let guard = SessionGuard {
        transport,
        session_id,
    };
    let resp = guard.transport.post(
        guard.session_id.as_deref(),
        &call_tool_body(2, tool, arguments),
    )?;
    let result = parse_rpc_payload(&resp.content_type, &resp.body)?;
    Ok(decode_call_result(server_name, tool, &result))
}
