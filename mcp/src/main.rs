//! FFM MCP Server — Model Context Protocol server for `FunnyFileManager`.
//!
//! Composes tool confinement, session authority, SDK handler wiring, and startup.

use rmcp::{transport::stdio, ErrorData as McpError, ServiceExt};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tracing::{info, warn};

mod automation;
mod checksum;
mod cleanup;
mod cli;
mod content_search;
mod conversions;
mod directory_tools;
mod fsops;
mod globmatch;
mod guards;
mod http;
mod kdbx;
mod logging;
mod naming;
mod paths;
mod pattern_search;
mod replace;
mod reports;
mod s3_listing;
mod s3_profiles;
// The tool list lives in its own import-free file so the sibling crate's MCP
// status screen can `include!` it instead of keeping a second copy.
mod server;
mod telemetry;
mod tool_names;
mod tools;
mod walk;
pub use guards::{ApplicationAccess, KdbxAccess, WriteAccess};
pub use logging::LogFormat;
pub use server::{FfmServer, RequestTimeout, ServerOptions};
pub use telemetry::{CallOutcome, InFlightGuard, MetricsSnapshot, ServerMetrics};
pub use tool_names::TOOL_NAMES;
pub use tools::catalog::{GroupScope, ToolFilter, ToolGroup, ToolName};

// What the tool modules beside this file import from the crate root, where
// these items lived before the tools moved out.
use checksum::checksum_of;
use conversions::{format_size, saturating_u64};
use tools::analysis::{AnalyseParams, DuplicatesParams};
use tools::listing::SortDirectoryParams;
use tools::patterns::{DeleteByPatternParams, GlobParams, ReplaceParams};
use tools::search::GrepParams;
use tools::{json_response, system::dirs_home};
use walk::{collect_files, content_kind, walkable_type, CollectedFile, WALK_BUDGET};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_conversions;
#[cfg(test)]
mod tests_guards;
#[cfg(test)]
mod tests_kdbx;
#[cfg(test)]
mod tests_tools;

impl FfmServer {
    /// Fails with a read-only error when the server was started in readonly mode.
    fn require_readwrite(&self) -> Result<(), McpError> {
        guards::require_readwrite(self.inner.write_access)
    }

    /// Fails with a disabled error when the kbdx tool is not enabled.
    fn require_kdbx_allowed(&self) -> Result<(), McpError> {
        guards::require_kdbx_allowed(self.inner.kdbx_access)
    }

    /// Resolve an existing caller-supplied path, confined to the server root.
    fn safe_path(&self, raw: &str) -> Result<PathBuf, McpError> {
        paths::sanitize_path(self.root(), raw).map_err(|e| McpError::invalid_params(e, None))
    }

    fn safe_dir(&self, raw: &str) -> Result<PathBuf, McpError> {
        let path = self.safe_path(raw)?;
        if !path.is_dir() {
            return Err(McpError::invalid_params(
                format!("not a directory: {}", path.display()),
                None,
            ));
        }
        Ok(path)
    }

    fn safe_file(&self, raw: &str) -> Result<PathBuf, McpError> {
        let path = self.safe_path(raw)?;
        if !path.is_file() {
            return Err(McpError::invalid_params(
                format!("not a file: {}", path.display()),
                None,
            ));
        }
        Ok(path)
    }

    /// Same, for paths that do not exist yet (create/write destinations).
    fn safe_path_create(&self, raw: &str) -> Result<PathBuf, McpError> {
        paths::sanitize_path_create(self.root(), raw).map_err(|e| McpError::invalid_params(e, None))
    }

    /// Same, but keeps a final symlink unresolved — for operations that must
    /// act on the link itself rather than on its target.
    fn safe_path_nofollow(&self, raw: &str) -> Result<PathBuf, McpError> {
        paths::sanitize_path_nofollow(self.root(), raw)
            .map_err(|e| McpError::invalid_params(e, None))
    }

    /// Same as `safe_path_nofollow`, for one entry of a batch: the reason an
    /// entry is refused is reported beside it instead of failing the call.
    fn safe_path_nofollow_entry(&self, raw: &str) -> Result<PathBuf, String> {
        paths::sanitize_path_nofollow(self.root(), raw)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match cli::parse_process_args().map_err(io::Error::other)? {
        cli::CliAction::Help(text) | cli::CliAction::Version(text) => {
            use std::io::Write as _;
            let mut stdout = io::stdout().lock();
            stdout.write_all(text.as_bytes())?;
            stdout.write_all(b"\n")?;
        }
        cli::CliAction::Run(run) => run_server(*run).await?,
    }
    Ok(())
}

async fn run_server(run: cli::RunConfig) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    logging::init_logging(if run.server.log_json {
        LogFormat::Json
    } else {
        LogFormat::from_env()
    });
    let root = paths::resolve_root()?;
    let srv = &run.server;
    serve_transport(
        FfmServer::from_cli_spec(
            root.clone(),
            &srv.tools,
            &srv.disable_tools,
            srv.request_timeout_secs,
        )?,
        &root,
        run.transport,
    )
    .await?;
    info!("ffm-mcp server stopped");
    Ok(())
}

async fn serve_transport(
    server: FfmServer,
    root: &Path,
    transport: cli::TransportConfig,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!(root = %root.display(), tools = server.tool_count(), "ffm-mcp server starting");
    let application = Arc::clone(&server.inner.application);
    let outcome = run_transport(server, root, transport).await;
    application.close_all().await;
    drop(application);
    outcome
}

async fn run_transport(
    server: FfmServer,
    root: &Path,
    transport: cli::TransportConfig,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match transport {
        cli::TransportConfig::Stdio => drop(server.serve(stdio()).await?.waiting().await?),
        cli::TransportConfig::Http(mut cfg) => {
            if cfg.token_from_cli {
                warn!("passing --token on argv exposes it in process listings; prefer --token-file or FFM_MCP_AUTH_TOKEN");
            }
            if let Some(path) = cfg.token_file.as_deref() {
                cfg.token = Some(fsops::read_bounded_token(path).map_err(io::Error::other)?);
            }
            let probe = root.to_path_buf();
            let deps = http::HttpDeps {
                tool_count: server.tool_count(),
                metrics: Arc::clone(server.metrics()),
                root_check: Arc::new(move || probe.is_dir()),
            };
            http::serve_with_deps(server, cfg, deps, http::shutdown_on_signal()).await?;
        }
    }
    Ok(())
}
