//! Purpose: What the answer to the generic input and question dialogs does.
//!
//! The dialogs know nothing about sessions; this is the one match from a
//! purpose to its operation, so a feature that needs a line of text or a
//! yes/no adds a purpose and an arm here and owns nothing in `popup` or `ui`.

use crate::models::{App, InputPurpose, QuestionPurpose};

/// OK in the input dialog, once it has closed.
pub fn submit_input(app: &mut App, purpose: InputPurpose, typed: &str) {
    match purpose {
        InputPurpose::TorrentFolder(source) => super::dispatch::submit_torrent(app, source, typed),
        InputPurpose::ImportNetBox => super::sessions::import::submit(app, typed),
        InputPurpose::DuplicateSession(name) => {
            let outcome = super::sessions::duplicate(app, &name, typed);
            super::sessions::report(app, outcome);
        }
        InputPurpose::FtpConnect(side) => super::remote::quick::submit(app, side, typed),
    }
}

/// Yes in the question dialog, once it has closed.
pub fn confirm_question(app: &mut App, purpose: QuestionPurpose) {
    match purpose {
        QuestionPurpose::ResetClient(client) => super::dispatch::chats::confirm(app, client, true),
        QuestionPurpose::ArchiveChats(client) => {
            super::dispatch::chats::confirm(app, client, false);
        }
        QuestionPurpose::DeleteSession(name) => {
            let outcome = super::sessions::delete(app, &name);
            super::sessions::report(app, outcome);
        }
    }
}

#[cfg(test)]
mod tests;
