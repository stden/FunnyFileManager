//! Viewer-producing operations.
//!
use crate::command::language::SettingsPage;
use std::{io, path::PathBuf};

mod dir_size;
pub mod image;
mod mcp_status;

use crate::fileload::{open_regular_with_metadata, read_for_text_ui, Loaded};
use crate::models::{App, Overlay, Viewer};
use crate::status::Status;
pub(super) use mcp_status::mcp_client_lines;
use mcp_status::remote_http_lines;

// The tool list comes from the MCP server crate verbatim.
//
// WHY `include!` and not a copy: `mcp` is a *binary* crate, so it cannot be
// depended on, and the hand-kept copy that used to live here drifted — it
// advertised `open_editor` long after that tool was deleted and claimed 38
// tools when 41 were registered. Sharing the one file makes the screen and the
// server unable to disagree; `mcp`'s `tool_names_match_the_registered_router`
// pins that file to the router it actually builds. Do not re-inline this list.
include!("../../mcp/src/tool_names.rs");

/// Names per line in the tool list — three of the longest names plus their
/// separators still fit the viewer's width on an 80-column terminal.
const TOOLS_PER_LINE: usize = 3;

/// The tool list as indented, comma-separated viewer lines.
fn tool_list_lines() -> Vec<String> {
    TOOL_NAMES
        .chunks(TOOLS_PER_LINE)
        .map(|chunk| format!("  {}", chunk.join(", ")))
        .collect()
}

/// Show MCP server status and installation info (F11 → MCP status, or
/// `:mcp`).
///
/// The same survey the Install MCP server dialog makes, for both scopes, on
/// the machine `app.live.mcp_host` describes and the active panel's folder.
pub fn open_mcp_status(app: &mut App) -> io::Result<()> {
    let folder = crate::ops::mcp_install::active_folder(app);
    let mut lines = vec![
        // Counted from the list itself, never written out by hand.
        format!("FFM MCP Server — {} AI Tools", TOOL_NAMES.len()),
        String::new(),
    ];
    lines.extend(mcp_client_lines(&app.live.mcp_host, folder));
    lines.extend([
        String::new(),
        "Commands:".to_owned(),
        "  F9 Commands > Install MCP server   Register ffm-mcp with these clients".to_owned(),
        "  :mcp                               Show this screen".to_owned(),
        String::new(),
    ]);
    lines.extend(remote_http_lines());
    lines.push("Tools:".to_owned());
    lines.extend(tool_list_lines());

    app.set_overlay(Overlay::Viewer(Viewer::report("MCP Server Status", lines)));
    app.set_status(Status::CommandOutput(
        "MCP Server — press Esc to close".to_owned(),
    ));
    Ok(())
}

pub fn handle_view(app: &mut App) -> io::Result<()> {
    if let Some(path) = image::selected(app) {
        image::open(app, path);
        return Ok(());
    }
    #[cfg(feature = "keepass")]
    if crate::ops::vault::open_vault_if_kdbx(app) {
        return Ok(());
    }
    if app.get_active_panel().selected_is_parent_dir() {
        dir_size::measure_panel(app);
        return Ok(());
    }
    let Some(selected) = app.get_active_panel().selected_path() else {
        return Ok(());
    };
    view_path(app, selected)
}

pub fn view_path(app: &mut App, selected: PathBuf) -> io::Result<()> {
    view_path_with(app, selected, read_for_text_ui)
}

fn view_path_with(
    app: &mut App,
    selected: PathBuf,
    load: fn(&std::path::Path) -> io::Result<Loaded>,
) -> io::Result<()> {
    // Far measures a directory in-place in the panel's Size column rather than
    // opening a viewer or modal dialog.
    if selected.is_dir() {
        dir_size::measure_one(app, &selected);
        return Ok(());
    }
    if crate::images::is_supported_path(&selected) {
        image::open(app, selected);
        return Ok(());
    }
    // `read_for_text_ui` owns both guards F3 needs: it refuses anything that is
    // not a regular file (a FIFO would block the whole event loop in
    // `File::open`, /dev/zero would be read until the OOM killer fires — both
    // report `len() == 0`, so the size check alone never saw them), and it
    // bounds the read itself.
    match load(&selected).map_err(crate::utils::FailedAt::for_path(&selected))? {
        Loaded::Bytes(bytes) => show_file_bytes(app, selected, &bytes),
        Loaded::NotRegular => {
            app.set_status(Status::NotRegularFile(selected.display().to_string()));
        }
        Loaded::TooLarge(_) => open_large_file(app, &selected)?,
    }
    Ok(())
}

fn open_large_file(app: &mut App, selected: &std::path::Path) -> io::Result<()> {
    let tab_size = app.settings.number(SettingsPage::Viewer).max(1);
    let (file, meta) = open_regular_with_metadata(selected, std::fs::OpenOptions::new().read(true))
        .map_err(crate::utils::FailedAt::for_path(selected))?;
    let viewer = Viewer::windowed(selected.to_path_buf(), file, meta.len(), tab_size)
        .map_err(crate::utils::FailedAt::for_path(selected))?;
    app.set_status(Status::Viewing(selected.display().to_string()));
    app.view_history.touch(selected);
    app.set_overlay(Overlay::Viewer(viewer));
    Ok(())
}

fn show_file_bytes(app: &mut App, selected: PathBuf, bytes: &[u8]) {
    app.set_status(Status::Viewing(selected.display().to_string()));
    app.view_history.touch(&selected);
    let tab_size = app.settings.number(SettingsPage::Viewer).max(1);
    app.set_overlay(Overlay::Viewer(Viewer::file_with_options(
        selected, bytes, tab_size,
    )));
}

// FIFOs and device nodes are the inputs these tests need; neither exists on
// Windows, so the whole module is Unix-only.
#[cfg(all(test, unix))]
mod tests_special_files;

#[cfg(test)]
mod tests;
