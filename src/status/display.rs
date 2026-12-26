//! Purpose: how each `Status` reads — its `Display` impl, one formatter per outcome family, and the `String` conversion.

use std::fmt;

use super::Status;

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        [
            Self::format_path,
            Self::format_view,
            Self::format_transfer,
            Self::format_archive,
            Self::format_panel,
            Self::format_bookmark,
            Self::format_editor,
            Self::format_file,
            Self::format_vault,
        ]
        .into_iter()
        .find_map(|render| render(self, f))
        .unwrap_or(Err(fmt::Error))
    }
}

/// What an error's message starts with, whichever outcome it reports.
pub(super) const ERROR_PREFIX: &str = "Error: ";

/// "archive" or "archives", as `count` of them read.
pub(super) const fn archive_noun(count: usize) -> &'static str {
    if count == 1 {
        "archive"
    } else {
        "archives"
    }
}

impl Status {
    fn format_path(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        self.path_message().map(|message| write!(f, "{message}"))
    }

    fn format_view(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::Cleared => Ok(()),
            Self::KeyHints => write!(
                f,
                "F1 Help  F3 View  F4 Edit  F5 Copy  F6 Move  F7 Mkdir  F8 Delete"
            ),
            Self::CommandOutput(text) => f.write_str(text),
            Self::ConsoleStarted(command) => write!(f, "Started in new console: {command}"),
            Self::PackageUpdateCancelled => write!(f, "Package update cancelled"),
            Self::FileTooLarge {
                megabytes,
                limit_megabytes,
            } => write!(
                f,
                "File too large to view ({megabytes:.1} MB, max {limit_megabytes:.0} MB)"
            ),
            _ => return None,
        })
    }

    fn format_transfer(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::Deleted { count } => write!(f, "Deleted {count} item(s)"),
            Self::Wipe(wipe) => write!(f, "{wipe}"),
            Self::Attributes(attributes) => write!(f, "{attributes}"),
            _ => return None,
        })
    }

    fn format_archive(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::Archive(archive) => write!(f, "{archive}"),
            _ => return None,
        })
    }

    fn format_panel(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::OpenedView(title) => write!(f, "Opened {title}"),
            Self::PanelsSwapped => write!(f, "Panels swapped"),
            Self::PanelsRefreshed => write!(f, "Panels refreshed"),
            Self::RefreshFailed(error) => write!(f, "Refresh failed: {error}"),
            Self::Sort(label) => write!(f, "Sort: {label}"),
            Self::Marked { count } => write!(f, "Marked {count} items"),
            Self::UnmarkedAll => write!(f, "Unmarked all"),
            _ => return None,
        })
    }

    fn format_bookmark(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::Bookmark(bookmark) => write!(f, "{bookmark}"),
            _ => return None,
        })
    }

    fn format_editor(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::EditDirUnsupported => write!(f, "Editing directories is not supported"),
            Self::FileTooLargeEdit {
                megabytes,
                limit_megabytes,
            } => write!(
                f,
                "File too large to edit ({megabytes:.1} MB, max {limit_megabytes:.0} MB)"
            ),
            Self::EditorExited { status } => write!(f, "Editor exited with status {status}"),
            Self::LaunchEditorFailed { error } => write!(f, "Failed to launch editor: {error}"),
            Self::SaveFailed { error } => write!(f, "Save failed: {error}"),
            Self::ChangesDiscarded => write!(f, "Changes discarded"),
            _ => return None,
        })
    }

    fn format_file(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::FilenameEmpty => write!(f, "Filename cannot be empty"),
            Self::CreatedFile(name) => write!(f, "Created file: {name}"),
            Self::CreateFileFailed { error } => write!(f, "Failed to create file: {error}"),
            Self::DeleteFailed { error } => write!(f, "Delete failed: {error}"),
            Self::DeleteCancelled => write!(f, "Delete cancelled"),
            Self::WipeCancelled => write!(f, "Wipe cancelled"),
            Self::TransferCancelled(purpose) => write!(f, "{} cancelled", purpose.title()),
            Self::TransferCancelledAfter { purpose, count } => {
                write!(f, "{} cancelled ({count} completed)", purpose.title())
            }
            Self::TransferCancelledInFolder { purpose, count } => write!(
                f,
                "{} cancelled ({count} selected items completed, current folder partially transferred)",
                purpose.title()
            ),
            Self::NothingToWipe => write!(f, "Nothing to wipe"),
            Self::Drive(drive) => write!(f, "{drive}"),
            _ => return None,
        })
    }

    fn format_vault(&self, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
        Some(match self {
            Self::Vault(vault) => write!(f, "{vault}"),
            Self::Error(error) => write!(f, "{ERROR_PREFIX}{error}"),
            Self::WindowsOnly { tool } => {
                write!(f, "Windows {tool} checker is only available on Windows")
            }
            _ => return None,
        })
    }
}

impl From<Status> for String {
    fn from(status: Status) -> Self {
        status.to_string()
    }
}

#[cfg(test)]
mod tests;
