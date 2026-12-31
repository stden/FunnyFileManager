//! Purpose: Verify `ServerHandler` dispatch (`spawn_blocking`, timeouts, metrics, and filtered tools).

use super::{finish_blocking_tool, log_tool_outcome, run_with_timeout};
use crate::{
    telemetry::CallOutcome, tools::catalog::ToolFilter, FfmServer, RequestTimeout, ServerOptions,
};
use rmcp::{
    model::{CallToolResponse, CallToolResult, ContentBlock},
    ErrorData as McpError, ServerHandler, ServiceExt,
};
use serde_json::json;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

async fn send_rpc<W, R>(
    cw: &mut W,
    lines: &mut tokio::io::Lines<BufReader<R>>,
    msg: &serde_json::Value,
) -> String
where
    W: AsyncWriteExt + Unpin,
    R: tokio::io::AsyncRead + Unpin,
{
    cw.write_all(format!("{msg}\n").as_bytes()).await.unwrap();
    lines.next_line().await.unwrap().unwrap()
}

async fn run_sample_session(server: FfmServer) {
    let (client_io, server_io) = tokio::io::duplex(16 * 1024);
    let serve_task = tokio::spawn(async move {
        server
            .serve(server_io)
            .await
            .unwrap()
            .waiting()
            .await
            .unwrap()
    });
    let (cr, mut cw) = tokio::io::split(client_io);
    let mut lines = BufReader::new(cr).lines();

    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"1"}}});
    assert_ne!(send_rpc(&mut cw, &mut lines, &init).await, "");
    cw.write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
        .await
        .unwrap();

    let call = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_directory","arguments":{"path":"."}}});
    assert!(send_rpc(&mut cw, &mut lines, &call)
        .await
        .contains("alpha.txt"));
    let missing = json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_directory","arguments":{"path":"missing"}}});
    assert!(send_rpc(&mut cw, &mut lines, &missing)
        .await
        .contains("error"));

    drop(cw);
    drop(lines);
    let _quit = serve_task.await.unwrap();
}

#[tokio::test]
async fn server_handler_runs_sync_tools_through_json_rpc_and_records_metrics() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("alpha.txt"), "hello").unwrap();
    let filter = ToolFilter::from_names(&["core".to_owned()], &[]).unwrap();
    let opts = ServerOptions {
        tool_filter: filter,
        ..ServerOptions::default()
    };
    let server = FfmServer::with_options(dir.path().canonicalize().unwrap(), &opts);
    assert_eq!(server.tool_count(), 14);
    assert_eq!(server.get_info().server_info.name, "ffm-mcp");
    let dbg = format!("{server:?}");
    assert!(dbg.contains("FfmServer") && dbg.contains("tools: 14"));

    run_sample_session(server.clone()).await;
    let snap = server.metrics().snapshot();
    drop(server);
    assert_eq!(
        (
            snap.tool_calls_total,
            snap.tool_errors_total,
            snap.in_flight
        ),
        (2, 1, 0)
    );
}

#[tokio::test]
async fn run_with_timeout_enforces_limit_and_log_outcome_covers_branches() {
    let err = run_with_timeout(
        RequestTimeout::Limit(Duration::from_millis(20)),
        "slow_tool",
        async {
            tokio::time::sleep(Duration::from_secs(5)).await;
            Ok(CallToolResult::success(vec![ContentBlock::text("late")]).into())
        },
    )
    .await
    .unwrap_err();
    assert!(err.message.contains("timed out"), "{}", err.message);

    let unlimited = run_with_timeout(RequestTimeout::Unlimited, "fast_tool", async {
        Ok(CallToolResult::success(vec![ContentBlock::text("ok")]).into())
    })
    .await;
    assert!(unlimited.is_ok());

    let ok_res: Result<CallToolResponse, McpError> =
        Ok(CallToolResult::success(vec![ContentBlock::text("ok")]).into());
    log_tool_outcome("view_file", 1, CallOutcome::Ok, &ok_res);
    log_tool_outcome("delete", 2, CallOutcome::Ok, &ok_res);
    log_tool_outcome("view_file", 3, CallOutcome::Error, &ok_res);
    let err_res: Result<CallToolResponse, McpError> = Err(McpError::internal_error("boom", None));
    log_tool_outcome("view_file", 4, CallOutcome::Error, &err_res);
}

#[tokio::test]
async fn finish_blocking_tool_maps_panicking_task_to_internal_error() {
    let joined = tokio::task::spawn_blocking(|| -> Result<CallToolResponse, McpError> {
        panic!("boom");
    })
    .await;
    let err = finish_blocking_tool(joined).unwrap_err();
    assert!(
        err.message.contains("blocking tool task failed"),
        "{}",
        err.message
    );

    let ok = finish_blocking_tool(Ok(Ok(CallToolResult::success(vec![ContentBlock::text(
        "ok",
    )])
    .into())));
    assert!(ok.is_ok());
}

#[test]
fn from_cli_spec_validates_filters_and_unlimited_timeout() {
    let dir = tempfile::tempdir().unwrap();
    let unlimited = FfmServer::from_cli_spec(dir.path().to_path_buf(), &[], &[], 0).unwrap();
    assert!(matches!(
        unlimited.inner.request_timeout,
        RequestTimeout::Unlimited
    ));
    drop(unlimited);
    let err = FfmServer::from_cli_spec(dir.path().to_path_buf(), &["bogus".to_owned()], &[], 10)
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
}
