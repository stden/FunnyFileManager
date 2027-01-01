//! `FfmServer` shared inner state, O(1) `Arc` handle, and builders.
//!
//! Path-safety helpers live in `main.rs`; `ServerHandler` dispatch lives in
//! `server/handler.rs`.

use crate::guards::{
    application_access_from_env, kdbx_access_from_env, write_access_from_env, ApplicationAccess,
    KdbxAccess, WriteAccess,
};
use crate::telemetry::ServerMetrics;
use crate::tools::catalog::ToolFilter;
use crate::tools::s3::cache::{AwsProfileName, S3ClientCache};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::ErrorData as McpError;
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod handler;
mod options;

pub use options::{RequestTimeout, ServerOptions};

/// Immutable server configuration and shared caches wrapped in an `Arc`.
pub struct FfmServerInner {
    pub(super) tool_router: ToolRouter<FfmServer>,
    pub(super) root: PathBuf,
    pub(super) write_access: WriteAccess,
    pub(super) kdbx_access: KdbxAccess,
    pub(super) application_access: ApplicationAccess,
    pub(super) application: Arc<crate::automation::SessionManager>,
    pub(super) s3_cache: S3ClientCache,
    pub(super) metrics: Arc<ServerMetrics>,
    pub(super) request_timeout: RequestTimeout,
}

/// O(1)-cloneable handle to the `FunnyFileManager` MCP server state.
#[derive(Clone)]
pub struct FfmServer {
    pub(super) inner: Arc<FfmServerInner>,
}

impl std::fmt::Debug for FfmServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FfmServer")
            .field("root", &self.inner.root)
            .field("write_access", &self.inner.write_access)
            .field("kdbx_access", &self.inner.kdbx_access)
            .field("application_access", &self.inner.application_access)
            .field("tools", &self.inner.tool_router.map.len())
            .finish_non_exhaustive()
    }
}

impl FfmServer {
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self::from_env_with_options(root, ToolFilter::default(), RequestTimeout::default())
    }

    /// Construct from CLI filter lists and timeout seconds plus environment guards.
    ///
    /// # Errors
    /// Returns [`std::io::ErrorKind::InvalidInput`] if a tool group or name in `tools`/`disable_tools` is invalid.
    pub fn from_cli_spec(
        root: PathBuf,
        tools: &[String],
        disable_tools: &[String],
        request_timeout_secs: u64,
    ) -> Result<Self, std::io::Error> {
        let filter = ToolFilter::from_names(tools, disable_tools)
            .map_err(|msg| std::io::Error::new(std::io::ErrorKind::InvalidInput, msg))?;
        let timeout = match request_timeout_secs {
            0 => RequestTimeout::Unlimited,
            secs => RequestTimeout::Limit(std::time::Duration::from_secs(secs)),
        };
        Ok(Self::from_env_with_options(root, filter, timeout))
    }

    /// Construct from process environment guards plus explicit tool filter and timeout.
    #[must_use]
    pub fn from_env_with_options(
        root: PathBuf,
        tool_filter: ToolFilter,
        request_timeout: RequestTimeout,
    ) -> Self {
        Self::build(
            root,
            &ServerOptions {
                write_access: write_access_from_env(),
                kdbx_access: kdbx_access_from_env(),
                application_access: application_access_from_env(),
                tool_filter,
                request_timeout,
            },
            Arc::new(crate::automation::SessionManager::from_environment()),
        )
    }

    /// Construct a deterministic server bypassing the process environment.
    #[must_use]
    pub fn with_config(root: PathBuf, write_access: WriteAccess, kdbx_access: KdbxAccess) -> Self {
        Self::with_options(
            root,
            &ServerOptions {
                write_access,
                kdbx_access,
                ..ServerOptions::default()
            },
        )
    }

    /// Construct a deterministic server with full [`ServerOptions`].
    #[must_use]
    pub fn with_options(root: PathBuf, options: &ServerOptions) -> Self {
        Self::build(
            root,
            options,
            Arc::new(crate::automation::SessionManager::default()),
        )
    }

    fn build(
        root: PathBuf,
        options: &ServerOptions,
        application: Arc<crate::automation::SessionManager>,
    ) -> Self {
        let mut tool_router = Self::tool_router();
        options.tool_filter.apply(&mut tool_router);
        Self {
            inner: Arc::new(FfmServerInner {
                tool_router,
                root,
                write_access: options.write_access,
                kdbx_access: options.kdbx_access,
                application_access: options.application_access,
                application,
                s3_cache: S3ClientCache::default(),
                metrics: Arc::new(ServerMetrics::new()),
                request_timeout: options.request_timeout,
            }),
        }
    }

    #[must_use]
    pub(crate) fn root(&self) -> &Path {
        &self.inner.root
    }

    #[must_use]
    pub fn metrics(&self) -> &Arc<ServerMetrics> {
        &self.inner.metrics
    }

    #[must_use]
    pub fn tool_count(&self) -> usize {
        self.inner.tool_router.map.len()
    }

    pub(crate) async fn s3_client(
        &self,
        raw_profile: &str,
    ) -> Result<aws_sdk_s3::Client, McpError> {
        let profile = AwsProfileName::parse(raw_profile)?;
        Ok(self.inner.s3_cache.get_or_create(&profile).await)
    }

    #[cfg(test)]
    pub(crate) fn enable_application_for_tests(&mut self) {
        self.inner = Arc::new(FfmServerInner {
            tool_router: Self::tool_router(),
            root: self.inner.root.clone(),
            write_access: self.inner.write_access,
            kdbx_access: self.inner.kdbx_access,
            application_access: ApplicationAccess::Enabled,
            application: Arc::clone(&self.inner.application),
            s3_cache: S3ClientCache::default(),
            metrics: Arc::clone(&self.inner.metrics),
            request_timeout: self.inner.request_timeout,
        });
    }

    #[cfg(test)]
    pub(crate) fn with_application_manager(
        mut self,
        manager: Arc<crate::automation::SessionManager>,
    ) -> Self {
        self.inner = Arc::new(FfmServerInner {
            tool_router: Self::tool_router(),
            root: self.inner.root.clone(),
            write_access: self.inner.write_access,
            kdbx_access: self.inner.kdbx_access,
            application_access: ApplicationAccess::Enabled,
            application: manager,
            s3_cache: S3ClientCache::default(),
            metrics: Arc::clone(&self.inner.metrics),
            request_timeout: self.inner.request_timeout,
        });
        self
    }
}
