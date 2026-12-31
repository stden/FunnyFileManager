//! Purpose: Serve the chosen transport, then release what the server holds.

use crate::{automation::SessionManager, cli, http};
use rmcp::{transport::stdio, ServerHandler, ServiceExt};
use std::sync::Arc;

/// `Send`, so that the outcome can be held while the sessions close.
type ServeResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

pub async fn serve_then_close<S>(
    server: S,
    application: Arc<SessionManager>,
    transport: cli::TransportConfig,
) -> ServeResult
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    close_after(application, serve_transport(server, transport)).await
}

/// Close the application sessions once serving ends, a failure included: no
/// child outlives the server.
async fn close_after(
    application: Arc<SessionManager>,
    serving: impl std::future::Future<Output = ServeResult>,
) -> ServeResult {
    let outcome = serving.await;
    application.close_all().await;
    outcome
}

async fn serve_transport<S>(server: S, transport: cli::TransportConfig) -> ServeResult
where
    S: ServerHandler + Clone + Send + Sync + 'static,
{
    match transport {
        cli::TransportConfig::Stdio => {
            drop(server.serve(stdio()).await?.waiting().await?);
        }
        cli::TransportConfig::Http(cfg) => {
            http::serve(server, cfg, http::shutdown_on_signal()).await?;
        }
    }
    Ok(())
}
