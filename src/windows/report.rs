//! Purpose: Diagnostic reports: collect native system information and show it
//! in a viewer. Compiled on Windows, and in tests on every platform.

use crate::models::{App, Viewer};
use std::io;

pub(super) const SYSTEM_MESSAGES_TITLE: &str = "Windows System Messages";
pub(super) const PERFORMANCE_TITLE: &str = "Windows Performance";

pub(super) fn report_lines(report: &str) -> Vec<String> {
    let mut lines: Vec<String> = report
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    if lines.is_empty() {
        lines.push("<no data>".to_owned());
    }

    lines
}

pub(super) fn open_report_viewer(app: &mut App, title: &str, report: &str) {
    app.set_overlay(crate::models::Overlay::Viewer(Viewer::report(
        title,
        report_lines(report),
    )));
    app.set_status(crate::status::Status::OpenedView(title.to_owned()));
}

pub(super) fn open_report_with<F>(app: &mut App, title: &str, runner: F) -> io::Result<()>
where
    F: FnOnce() -> io::Result<String>,
{
    let report = runner()?;
    open_report_viewer(app, title, &report);
    Ok(())
}
