//! Purpose: MCP initialize handshake, paginated `tools/list`, and `tools/call` orchestration.

use serde_json::Value;

use super::client::RpcTransport;
use super::protocol::{
    call_tool_body, decode_call_result, decode_tools, initialize_body, initialized_notification,
    list_tools_body, parse_rpc_payload,
};
use crate::values::mcp_remote::{McpCallResult, McpRemoteError, McpTool};

/// Pages of `tools/list` read before the server is taken for one that never
/// stops naming another page.
const MAX_TOOL_PAGES: u64 = 100;

/// Run `work` in a session of its own, closed however `work` ends.
fn with_session<T>(
    transport: &mut dyn RpcTransport,
    work: impl FnOnce(&mut dyn RpcTransport, Option<&str>) -> Result<T, McpRemoteError>,
) -> Result<T, McpRemoteError> {
    let init = transport.post(None, &initialize_body(1))?;
    let session_id = init.session_id.as_deref();
    let done = parse_rpc_payload(&init.content_type, &init.body).and_then(|_| {
        drop(transport.post(session_id, &initialized_notification()));
        work(transport, session_id)
    });
    if let Some(id) = session_id {
        transport.close(id);
    }
    done
}

/// Handshake + paginated `tools/list` against an MCP endpoint.
pub fn list_tools_with(
    transport: &mut dyn RpcTransport,
    disabled_tools: &[String],
) -> Result<Vec<McpTool>, McpRemoteError> {
    let mut all = with_session(transport, |transport, session_id| {
        collect_tools(transport, session_id, disabled_tools)
    })?;
    all.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(all)
}

fn collect_tools(
    transport: &mut dyn RpcTransport,
    session_id: Option<&str>,
    disabled_tools: &[String],
) -> Result<Vec<McpTool>, McpRemoteError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    for page in 0..MAX_TOOL_PAGES {
        // Request 1 was the handshake.
        let resp = transport.post(session_id, &list_tools_body(page + 2, cursor.as_deref()))?;
        let result = parse_rpc_payload(&resp.content_type, &resp.body)?;
        let (batch, next) = decode_tools(&result, disabled_tools)?;
        all.extend(batch);
        cursor = next;
        if cursor.is_none() {
            return Ok(all);
        }
    }
    Err(McpRemoteError::Protocol(format!(
        "MCP server listed more than {MAX_TOOL_PAGES} pages of tools"
    )))
}

/// Handshake + `tools/call` against an MCP endpoint.
pub fn call_tool_with(
    transport: &mut dyn RpcTransport,
    server_name: &str,
    tool: &str,
    arguments: &Value,
) -> Result<McpCallResult, McpRemoteError> {
    with_session(transport, |transport, session_id| {
        let resp = transport.post(session_id, &call_tool_body(2, tool, arguments))?;
        let result = parse_rpc_payload(&resp.content_type, &resp.body)?;
        Ok(decode_call_result(server_name, tool, &result))
    })
}
