//! Changes to a single issue are staged until explicit confirmation.

use super::{Dialog, Field, Mode, Request};
use crate::lineedit::LineEditor;

impl Dialog {
    pub(crate) fn edit(&mut self) {
        if let Some(issue) = self.issues.get(self.selected) {
            self.mode = Mode::Edit {
                title: LineEditor::new(&issue.title),
                description: LineEditor::new(&issue.description),
                field: Field::Title,
            };
            self.error = None;
        }
    }

    pub(crate) fn save(&mut self) {
        let Mode::Edit {
            title, description, ..
        } = &self.mode
        else {
            return;
        };
        let Some(issue) = self.issues.get(self.selected) else {
            return;
        };
        if title.text().trim().is_empty() {
            self.error = Some("Enter an issue title".into());
            return;
        }
        let title = (title.text() != issue.title).then(|| title.text().to_owned());
        let description =
            (description.text() != issue.description).then(|| description.text().to_owned());
        if title.is_none() && description.is_none() {
            self.mode = Mode::List;
            self.error = None;
            return;
        }
        self.queue(
            Request::Update {
                id: issue.id.clone(),
                title,
                description,
            },
            self.page,
        );
    }
}
