//! Dispatch built-in tools, reports and web services.
use crate::{
    command::Tool,
    models::{App, InputPrompt, InputPurpose, Overlay, Viewer},
    status::Status,
};
use std::io;
pub(in crate::ops) mod chats;
mod llms;
mod markdown;
mod seo;
mod torrent;

pub(super) fn run(app: &mut App, tool: Tool) -> io::Result<()> {
    let panel = app.get_active_panel_ref();
    let (title, lines) = match tool {
        Tool::Chats => return chats::open(app),
        Tool::SearchConsole => return search_console(app),
        Tool::Linear => return crate::ops::linear::open(app),
        Tool::Debug => ("Diagnostics", app.performance.diagnostics()),
        Tool::Pdf(_) | Tool::Markdown(_) => return markdown::open(app, tool),
        Tool::Models => ("Local models and AI clients", llms::report(app)),
        Tool::Events {
            channel,
            filter,
            limit,
        } => ("Windows Event Log", events(channel, filter, limit)?),
        Tool::Audit(_) | Tool::Add(_) if panel.kind.is_netbox() => {
            return Err(io::Error::other("Choose a local folder first"))
        }
        Tool::Audit(path) => ("SEO audit", seo::run(&panel.path.join(path))?),
        Tool::Add(source) => {
            ask_folder(app, source);
            return Ok(());
        }
        action => ("Torrents", torrent::run(&panel.path, action, None)?),
    };
    show(app, title, lines);
    Ok(())
}

fn search_console(app: &mut App) -> io::Result<()> {
    use crate::models::{services::linear::Access, TerminalMode};
    // The chooser decodes "continue" once. Preserve the encoded colon in resource_id.
    const CHOOSER: &str = concat!(
        "https://accounts.google.com/AccountChooser?continue=",
        "https%3A%2F%2Fsearch.google.com%2Fsearch-console%3Fresource_id%3Dsc-domain%253Avivasan.app"
    );
    if app.live.web_services == Access::Offline || app.live.terminal_mode == TerminalMode::Headless
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Google Search Console requires a live interactive session",
        ));
    }
    crate::ops::system_open::open(std::path::Path::new(CHOOSER))?;
    app.set_status(Status::CommandOutput(
        "Choose a Google account in the browser to open Google Search Console for vivasan.app"
            .into(),
    ));
    Ok(())
}

fn desktop_folder(
    desktop: Option<std::path::PathBuf>,
    home: impl FnOnce() -> Option<std::path::PathBuf>,
) -> Option<std::path::PathBuf> {
    desktop.or_else(|| home().map(|path| path.join("Desktop")))
}

fn ask_folder(app: &mut App, source: String) {
    let desktop = desktop_folder(
        directories::UserDirs::new()
            .and_then(|dirs| dirs.desktop_dir().map(std::path::Path::to_path_buf)),
        crate::config::user_home,
    );
    let path = desktop
        .as_deref()
        .and_then(std::path::Path::to_str)
        .unwrap_or_default();
    app.set_overlay(Overlay::InputPrompt(Box::new(InputPrompt::new(
        InputPurpose::TorrentFolder(source),
        path,
    ))));
}
pub(in crate::ops) fn submit_torrent(app: &mut App, source: String, typed: &str) {
    submit_torrent_with(app, source, typed, torrent::run);
}

fn submit_torrent_with(
    app: &mut App,
    source: String,
    typed: &str,
    runner: fn(&std::path::Path, Tool, Option<&std::path::Path>) -> io::Result<Vec<String>>,
) {
    let root = &app.get_active_panel_ref().path;
    let result =
        destination(root, typed).and_then(|dir| runner(root, Tool::Add(source), Some(&dir)));
    match result {
        Ok(lines) => show(app, "Torrents", lines),
        Err(error) => app.set_status(Status::Error(error.to_string())),
    }
}

fn destination(root: &std::path::Path, typed: &str) -> io::Result<std::path::PathBuf> {
    if typed.trim().is_empty() {
        return Err(io::Error::other("Choose a download folder"));
    }
    let folder = root.join(crate::command::expand_tilde(std::path::Path::new(
        typed.trim(),
    )));
    if !folder.is_dir() {
        return Err(io::Error::other("Download folder does not exist"));
    }
    Ok(folder)
}

fn show(app: &mut App, title: &str, mut lines: Vec<String>) {
    for line in &mut lines {
        line.retain(|c| !c.is_control());
    }
    app.set_overlay(Overlay::Viewer(Viewer::report(title, lines)));
    app.set_status(Status::OpenedView(title.to_owned()));
}

#[cfg(windows)]
fn events(channel: &str, filter: &str, limit: usize) -> io::Result<Vec<String>> {
    let events = crate::platform::query_events(channel, filter, limit)?;
    let mut lines = vec![format!(
        "{channel} | {} events | newest first (UTC)",
        events.len()
    )];
    for event in events {
        lines.push(crate::windows::event_xml::format_event_line(
            &event.xml,
            &event.message,
        )?);
    }
    Ok(lines)
}

#[cfg(not(windows))]
fn events(_: &str, _: &str, _: usize) -> io::Result<Vec<String>> {
    Err(io::Error::other("Event Log requires Windows"))
}

#[cfg(test)]
mod tests;
