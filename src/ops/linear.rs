//! Live Linear connection and issue requests. The personal key never enters command history.

mod client;
#[cfg(test)]
mod tests;

use crate::models::services::linear::{Access, Dialog, Key, Reply, Request};
use crate::models::{App, Overlay, TerminalMode};
use std::{io, sync::Arc};

pub type Response = Result<Reply, String>;
pub struct Job(Access, Key, Request);

pub fn open(app: &mut App) -> io::Result<()> {
    if !live(app) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Linear requires a live interactive session without --record",
        ));
    }
    let mut dialog = Dialog::default();
    let key = std::env::var("LINEAR_API_KEY").unwrap_or_default();
    if !key.is_empty() {
        dialog.connect(key);
    }
    app.set_overlay(Overlay::Linear(Box::new(dialog)));
    Ok(())
}

fn live(app: &App) -> bool {
    app.live.web_services == Access::Network && app.live.terminal_mode == TerminalMode::Interactive
}

pub fn connect_from_clipboard(app: &mut App) {
    if !live(app) {
        return;
    }
    let Overlay::Linear(dialog) = &mut app.overlay else {
        return;
    };
    match app
        .clipboard
        .backend_mut()
        .and_then(|c| c.get_native().ok())
    {
        Some(key) => dialog.connect(key),
        None => {
            dialog.error =
                Some("Cannot read the clipboard. Copy a Linear personal API key first.".into());
        }
    }
}

pub fn take(app: &mut App) -> Option<(Arc<()>, (), Job)> {
    let access = if live(app) {
        Access::Network
    } else {
        Access::Offline
    };
    let Overlay::Linear(dialog) = &mut app.overlay else {
        return None;
    };
    let (key, request) = dialog.take()?;
    Some((
        Arc::clone(&dialog.generation),
        (),
        Job(access, key, request),
    ))
}

pub fn execute(Job(access, key, request): Job) -> Response {
    match access {
        Access::Offline | Access::BrowserOnly => Err("Linear is offline".into()),
        Access::Network => client::execute(key.trim(), &request),
    }
}

pub fn fallback(_: &Job) -> Response {
    Err("Linear worker stopped. Refresh before retrying.".into())
}

pub fn publish(app: &mut App, generation: &Arc<()>, (): (), reply: Response) {
    if let Overlay::Linear(dialog) = &mut app.overlay {
        if Arc::ptr_eq(generation, &dialog.generation) {
            dialog.finish(reply);
        }
    }
}
