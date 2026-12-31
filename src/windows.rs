//! Purpose: Contains Windows-specific behavior and diagnostic helpers.
//!
//! Includes native system-message and performance reports, plus re-exports of
//! the console path spelling and the job object that owns a process tree.

use crate::models::App;
use std::io;

#[cfg(windows)]
mod console;
#[cfg(any(test, windows))]
pub(crate) mod event_xml;
#[cfg(any(test, windows))]
mod perf_report;
#[cfg(windows)]
mod process_tree;
#[cfg(any(test, windows))]
mod report;

#[cfg(windows)]
pub(crate) use console::console_directory;
#[cfg(windows)]
pub(crate) use process_tree::{disarm_kill_on_close, private_terminal_job, process_tree_job};
#[cfg(any(test, windows))]
use report::{open_report_with, PERFORMANCE_TITLE, SYSTEM_MESSAGES_TITLE};

pub fn open_windows_system_messages(app: &mut App) -> io::Result<()> {
    #[cfg(windows)]
    {
        open_report_with(
            app,
            SYSTEM_MESSAGES_TITLE,
            event_xml::collect_system_messages,
        )
    }

    #[cfg(not(windows))]
    {
        app.set_status(crate::status::Status::WindowsOnly { tool: "system" });
        Ok(())
    }
}

pub fn open_windows_performance_checker(app: &mut App) -> io::Result<()> {
    #[cfg(windows)]
    {
        open_report_with(
            app,
            PERFORMANCE_TITLE,
            perf_report::collect_performance_report,
        )
    }

    #[cfg(not(windows))]
    {
        app.set_status(crate::status::Status::WindowsOnly {
            tool: "performance",
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
#[cfg(windows)]
mod tests_process_tree;
