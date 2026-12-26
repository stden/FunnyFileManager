//! Purpose: Exercise `HttpRpcTransport::from_server` process-env header resolution.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use super::super::client::HttpRpcTransport;
use crate::values::mcp_remote::{HttpMcpServer, McpRemoteError};

static MCP_ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvVarGuard(&'static str, Option<std::ffi::OsString>);

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        match &self.1 {
            Some(prev) => std::env::set_var(self.0, prev),
            None => std::env::remove_var(self.0),
        }
    }
}

#[test]
fn from_server_expands_process_env_and_rejects_invalid_headers() {
    let _lock = MCP_ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let _guard = EnvVarGuard("FFM_MCP_HDR_TEST", std::env::var_os("FFM_MCP_HDR_TEST"));
    std::env::set_var("FFM_MCP_HDR_TEST", "secret-val");

    let srv = HttpMcpServer {
        url: "https://mcp.example.test/svc".into(),
        headers: BTreeMap::from([("x-test".into(), "${FFM_MCP_HDR_TEST}".into())]),
        ..Default::default()
    };
    assert!(HttpRpcTransport::from_server(&srv).is_ok());
    assert!(matches!(
        HttpRpcTransport::from_server_with(&srv, |_| Some("bad\nval".into())),
        Err(McpRemoteError::Config(_))
    ));
}
