//! Representative editable forms, warnings and every static menu dialog.

use std::path::PathBuf;

use crate::models::{Confirm, FilterPrompt, NamePrompt, Overlay, ShortcutList};

use super::{overlay, Case};

pub(super) fn cases() -> Vec<Case> {
    let mut cases = name_forms();
    cases.extend(confirmations());
    cases.push(overlay(
        "shortcuts",
        Overlay::FolderShortcuts(ShortcutList::default()),
        &["Folder shortcuts", "Go"],
    ));
    cases.push(path_editor());
    cases.push(overlay(
        "filter",
        Overlay::Filter(FilterPrompt::default()),
        &["File panel filter", "Apply", "Cancel"],
    ));
    cases
}

fn name_forms() -> Vec<Case> {
    vec![
        overlay(
            "new-file",
            Overlay::NewFileInput("новый-界-e\u{301}.txt".into()),
            &["Create New File", "OK", "Cancel"],
        ),
        overlay(
            "rename",
            Overlay::NamePrompt(NamePrompt::rename("old.txt".into())),
            &["Rename", "OK", "Cancel"],
        ),
        overlay(
            "make-folder",
            Overlay::NamePrompt(NamePrompt::make_folder()),
            &["Make folder", "OK", "Cancel"],
        ),
    ]
}

fn confirmations() -> Vec<Case> {
    vec![
        overlay(
            "delete",
            Overlay::DeleteConfirm(vec![PathBuf::from("/ffm-quality/selected.txt")]),
            &["Delete", "Cancel"],
        ),
        overlay(
            "quit-yes",
            Overlay::QuitConfirm(Confirm::Yes),
            &["Quit", "Yes", "No"],
        ),
        overlay(
            "quit-no",
            Overlay::QuitConfirm(Confirm::No),
            &["Quit", "Yes", "No"],
        ),
    ]
}

fn path_editor() -> Case {
    use crate::path_env::{PathEditor, Scope, Snapshot, Validation};

    let mut editor = PathEditor::new(
        Scope::User,
        Snapshot {
            value: "/ffm-quality/missing".to_owned(),
            revision: String::new(),
            location: String::new(),
        },
    );
    editor
        .entries
        .first_mut()
        .expect("fixture entry")
        .validation = Validation::Missing;
    overlay(
        "path-error",
        Overlay::PathEditor(Box::new(editor)),
        &["PATH", "MISSING"],
    )
}
