//! Purpose: `ServerHandler` implementation with annotation-aware dispatch,
//! `spawn_blocking` offload for sync tools, request timeouts, and audit logging.

use super::{FfmServer, RequestTimeout};
use crate::telemetry::CallOutcome;
use crate::tools::catalog::{self, AuditVisibility, DispatchKind};
use rmcp::{
    handler::server::tool::ToolCallContext,
    model::{
        CallToolRequestParams, CallToolResponse, Implementation, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
    tool_handler, ErrorData as McpError, RoleServer, ServerHandler,
};
use std::time::Instant;

#[cfg(test)]
mod tests;

// Dispatch through the pre-built router inside `Arc<FfmServerInner>`.
#[tool_handler(router = self.inner.tool_router)]
#[expect(
    clippy::unused_async_trait_impl,
    reason = "rmcp's tool_handler macro generates async dispatch methods"
)]
impl ServerHandler for FfmServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "ffm-mcp",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(
                "FunnyFileManager MCP server — comprehensive file management tools for AI assistants. \
                 Supports local filesystem operations (list, view, create, copy, move, delete, search, grep, tree), \
                 pattern matching (glob, find with filters, replace in files, delete by pattern), \
                 batch operations, bookmarks, symlinks, permissions, checksums, \
                 read-only KeePass export to JSON, YAML, or dotenv text, \
                 S3 cloud storage (list profiles/buckets/objects, upload, download, delete, copy), \
                 and system information. File tools are confined to the allowed root. \
                 The separately enabled ffm_session_* tools control private headless FFM sessions \
                 with the user's full application authority, including shell, configuration, \
                 WSL and remote servers. They require FFM_MCP_ALLOW_APPLICATION=1 and a writable server; \
                 sessions can navigate outside the file-tool root."
                    .to_owned(),
            )
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let _guard = self.inner.metrics.enter_call();
        let tool_name = request.name.clone();
        let started = Instant::now();
        let outcome = run_with_timeout(
            self.inner.request_timeout,
            &tool_name,
            self.dispatch_tool(request, context),
        )
        .await;
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let call_outcome = classify_outcome(&outcome);
        self.inner.metrics.record_outcome(call_outcome);
        log_tool_outcome(&tool_name, elapsed_ms, call_outcome, &outcome);
        outcome
    }
}

fn classify_outcome(outcome: &Result<CallToolResponse, McpError>) -> CallOutcome {
    match outcome {
        Ok(CallToolResponse::Complete(res)) if res.is_error.unwrap_or(false) => CallOutcome::Error,
        Ok(_) => CallOutcome::Ok,
        Err(_) => CallOutcome::Error,
    }
}

impl FfmServer {
    async fn dispatch_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        match catalog::dispatch_kind(request.name.as_ref()) {
            DispatchKind::BlockingSync => {
                let server = self.clone();
                let handle = tokio::runtime::Handle::current();
                finish_blocking_tool(
                    tokio::task::spawn_blocking(move || {
                        let tcc = ToolCallContext::new(&server, request, context);
                        handle.block_on(server.inner.tool_router.call(tcc))
                    })
                    .await,
                )
            }
            DispatchKind::Async => {
                let tcc = ToolCallContext::new(self, request, context);
                self.inner.tool_router.call(tcc).await
            }
        }
    }
}

fn finish_blocking_tool(
    joined: Result<Result<CallToolResponse, McpError>, tokio::task::JoinError>,
) -> Result<CallToolResponse, McpError> {
    joined.map_err(|err| {
        McpError::internal_error(format!("blocking tool task failed: {err}"), None)
    })?
}

async fn run_with_timeout(
    limit: RequestTimeout,
    tool_name: &str,
    fut: impl std::future::Future<Output = Result<CallToolResponse, McpError>>,
) -> Result<CallToolResponse, McpError> {
    match limit {
        RequestTimeout::Unlimited => fut.await,
        RequestTimeout::Limit(timeout) => {
            tokio::time::timeout(timeout, fut)
                .await
                .map_err(|_elapsed| {
                    McpError::internal_error(
                        format!("tool `{tool_name}` timed out after {}s", timeout.as_secs()),
                        None,
                    )
                })?
        }
    }
}

fn log_tool_outcome(
    tool_name: &str,
    elapsed_ms: u64,
    call_outcome: CallOutcome,
    outcome: &Result<CallToolResponse, McpError>,
) {
    let visibility = catalog::audit_visibility(tool_name);
    match (call_outcome, outcome) {
        (CallOutcome::Ok, Ok(_)) => log_tool_success(tool_name, elapsed_ms, visibility),
        (CallOutcome::Error, Ok(_)) | (CallOutcome::Ok, Err(_)) => {
            log_tool_result_error(tool_name, elapsed_ms, visibility);
        }
        (CallOutcome::Error, Err(err)) => {
            let sensitive = matches!(visibility, AuditVisibility::Sensitive);
            tracing::warn!(
                tool = tool_name,
                elapsed_ms,
                ok = false,
                sensitive,
                code = err.code.0,
                "mcp tool call failed"
            );
        }
    }
}

fn log_tool_success(tool_name: &str, elapsed_ms: u64, visibility: AuditVisibility) {
    match visibility {
        AuditVisibility::Sensitive => {
            tracing::warn!(
                tool = tool_name,
                elapsed_ms,
                ok = true,
                sensitive = true,
                "mcp audit tool call"
            );
        }
        AuditVisibility::Standard => {
            tracing::info!(
                tool = tool_name,
                elapsed_ms,
                ok = true,
                sensitive = false,
                "mcp tool call"
            );
        }
    }
}

fn log_tool_result_error(tool_name: &str, elapsed_ms: u64, visibility: AuditVisibility) {
    let sensitive = matches!(visibility, AuditVisibility::Sensitive);
    tracing::warn!(
        tool = tool_name,
        elapsed_ms,
        ok = false,
        sensitive,
        "mcp tool returned error result"
    );
}
