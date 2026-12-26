//! Typed application status outcomes — a small DSL for the status bar.
//!
//! Handlers, the editor, and file operations *produce* a [`Status`] describing
//! what happened; this module formats each outcome into the status bar line
//! via [`Display`](std::fmt::Display) and [`App::set_status`](crate::models::App::set_status).

use std::path::PathBuf;

use crate::values::purpose::Purpose;

mod archive;
mod attributes;
mod bookmark;
mod cursor;
mod display;
mod drive;
mod failed_entry;
mod landed;
mod path_message;
mod seam;
mod secret;
mod vault;
mod wipe;

pub use archive::ArchiveStatus;
pub use attributes::AttributesStatus;
pub use bookmark::BookmarkStatus;
pub use cursor::StatusCursor;
pub(crate) use cursor::StatusDisplay;
pub use drive::DriveStatus;
pub use failed_entry::FailedEntry;
pub use landed::Landed;
pub use path_message::PathMessage;
pub use secret::Secret;
pub use vault::VaultStatus;
pub use wipe::WipeStatus;

/// A user-facing application outcome shown in the status bar.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Status {
    #[default]
    Cleared,
    KeyHints,
    Path(PathBuf),
    CommandOutput(String),
    ConsoleStarted(crate::command::ShellCommand),
    ProgramExited {
        program: PathBuf,
        status: std::process::ExitStatus,
    },
    CannotRun {
        program: PathBuf,
        error: String,
    },
    PackageUpdateCancelled,

    FileTooLarge {
        megabytes: f64,
        limit_megabytes: f64,
    },
    BinaryFile(String),
    NotRegularFile(String),
    Viewing(String),
    CreatedDir(String),
    CreatedDirs {
        count: usize,
        directory: PathBuf,
    },
    AlreadyExists(PathBuf),
    Linked {
        link: PathBuf,
        target: PathBuf,
    },
    Transferred {
        purpose: Purpose,
        landed: Landed,
        skipped: usize,
        renamed: usize,
    },
    CopiedWithErrors {
        count: usize,
        error_count: usize,
        first_error: FailedEntry,
    },
    MovedWithErrors {
        count: usize,
        error_count: usize,
        first_error: FailedEntry,
    },
    Deleted {
        count: usize,
    },
    DeletedWithErrors {
        count: usize,
        error_count: usize,
        first_error: FailedEntry,
    },
    Wipe(WipeStatus),
    Attributes(AttributesStatus),

    Opened(PathBuf),
    OpenedView(String),
    PanelsSwapped,
    PanelsRefreshed,
    RefreshFailed(String),
    Sort(String),
    Marked {
        count: usize,
    },
    UnmarkedAll,

    Bookmark(BookmarkStatus),

    Editing(String),
    Edited(String),
    CannotEdit {
        path: PathBuf,
        error: String,
    },
    EditDirUnsupported,
    FileTooLargeEdit {
        megabytes: f64,
        limit_megabytes: f64,
    },
    EditorExited {
        status: String,
    },
    LaunchEditorFailed {
        error: String,
    },
    Saved(PathBuf),
    SaveFailed {
        error: String,
    },
    ChangesDiscarded,

    Archive(ArchiveStatus),
    SetupSaved(PathBuf),

    FilenameEmpty,
    FileExists(String),
    CreatedFile(String),
    CreateFileFailed {
        error: String,
    },

    DeleteFailed {
        error: String,
    },
    DeleteCancelled,
    WipeCancelled,
    TransferCancelled(Purpose),
    TransferCancelledAfter {
        purpose: Purpose,
        count: usize,
    },
    TransferCancelledInFolder {
        purpose: Purpose,
        count: usize,
    },
    NothingToWipe,

    Drive(DriveStatus),
    Vault(VaultStatus),

    Error(String),
    ErrorAt(FailedEntry),
    WindowsOnly {
        tool: &'static str,
    },
}

#[cfg(test)]
mod tests;
