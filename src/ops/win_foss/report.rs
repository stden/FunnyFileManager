//! Purpose: Formats installed Windows apps and FOSS alternatives as Markdown and exports to panel.

use std::ffi::OsStr;
use std::io;
use std::path::PathBuf;

use crate::file_write::SyncPolicy;
use crate::models::win_foss::{
    AppStatus, FossAlternative, InstalledApp, InventoryCounts, WingetPackageId,
};
use crate::models::App;

const REPORT_FILE: &str = "windows-opensource-alternatives.md";

/// Formats the full inventory into structured Markdown sections.
#[must_use]
pub fn format_markdown(apps: &[InstalledApp]) -> String {
    let counts = InventoryCounts::from_apps(apps);
    let mut lines = vec![
        "# Windows Installed Software & OpenSource Alternatives".to_owned(),
        String::new(),
        counts.summary(),
        String::new(),
    ];
    push_replaceable_section(&mut lines, apps);
    push_oss_section(&mut lines, apps);
    push_other_section(&mut lines, apps);
    lines.join("\n")
}

fn push_replaceable_section(lines: &mut Vec<String>, apps: &[InstalledApp]) {
    lines.push("## Proprietary Software -> OpenSource Replacements".to_owned());
    lines.push(String::new());
    lines.push(
        "| Installed App | Version | Category | OpenSource Replacement | License | Winget ID |"
            .to_owned(),
    );
    lines.push("| --- | --- | --- | --- | --- | --- |".to_owned());
    for app in apps {
        if let AppStatus::Replaceable(matched) = app.status {
            lines.push(format_replaceable_row(
                app,
                matched.category.label(),
                matched.primary,
            ));
        }
    }
    lines.push(String::new());
}

fn format_replaceable_row(app: &InstalledApp, category: &str, primary: FossAlternative) -> String {
    let ver = app.version.as_deref().unwrap_or("-");
    let winget = primary.winget_id.map_or("-", WingetPackageId::as_str);
    format!(
        "| {} | {ver} | {category} | {} — {} | {} | `{winget}` |",
        escape_cell(app.name.as_str()),
        primary.name,
        primary.note,
        primary.license,
    )
}

fn push_oss_section(lines: &mut Vec<String>, apps: &[InstalledApp]) {
    lines.push("## Already OpenSource Installed".to_owned());
    lines.push(String::new());
    lines.push("| Application | Version | Category | License |".to_owned());
    lines.push("| --- | --- | --- | --- |".to_owned());
    for app in apps {
        let AppStatus::AlreadyOpenSource { category, license } = app.status else {
            continue;
        };
        let ver = app.version.as_deref().unwrap_or("-");
        lines.push(format!(
            "| {} | {ver} | {} | {license} |",
            escape_cell(app.name.as_str()),
            category.label()
        ));
    }
    lines.push(String::new());
}

fn push_other_section(lines: &mut Vec<String>, apps: &[InstalledApp]) {
    lines.push("## Other Installed Software / Drivers / Runtimes".to_owned());
    lines.push(String::new());
    for app in apps {
        if matches!(app.status, AppStatus::Other) {
            let ver = app.version.as_deref().unwrap_or("-");
            lines.push(format!("- {} ({ver}, {})", app.name, app.source.label()));
        }
    }
}

fn escape_cell(raw: &str) -> String {
    raw.replace('|', "\\|")
}

/// Writes `windows-opensource-alternatives.md` (or a unique variant) to the active panel.
pub(super) fn export_to_panel(app: &mut App, apps: &[InstalledApp]) -> io::Result<PathBuf> {
    let text = format_markdown(apps);
    let dir = app.get_active_panel_ref().path.clone();
    let dest = crate::utils::unique_destination(&dir, OsStr::new(REPORT_FILE))?;
    crate::file_write::replace_owner_only(&dest, "win-foss", &text, SyncPolicy::Skip)?;
    drop(crate::utils::refresh_panels(app));
    Ok(dest)
}
