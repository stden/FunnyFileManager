//! Purpose: Draws the Folder shortcuts dialog (`Commands -> Folder shortcuts`).

use ratatui::Frame;

use super::dialog::{render_tracked, Button, Ground, Row};
use crate::models::{BookmarkSlot, Bookmarks, ShortcutList};

const TITLE: &str = "Folder shortcuts";

const SLOT_CAPTIONS: [&str; BookmarkSlot::COUNT] = [
    "&0:", "&1:", "&2:", "&3:", "&4:", "&5:", "&6:", "&7:", "&8:", "&9:",
];

pub(super) fn render(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog: &ShortcutList,
    bookmarks: &Bookmarks,
) {
    let values: Vec<String> = (0..BookmarkSlot::COUNT)
        .map(|index| slot_label(bookmarks, index))
        .collect();
    let rows: Vec<Row<'_>> = (0..BookmarkSlot::COUNT)
        .map(|index| {
            let caption = SLOT_CAPTIONS.get(index).copied().unwrap_or("");
            let value = values.get(index).map_or("", String::as_str);
            Row::Field {
                caption,
                value,
                focused: index == dialog.cursor,
                enabled: true,
                edit: None,
            }
        })
        .collect();
    let buttons = [
        Button::new("&Go").default_button(),
        Button::new("&Set"),
        Button::new("&Del"),
        Button::new("Close"),
    ];
    let _ = render_tracked(f, tracker, TITLE, Ground::Prompt, &rows, &buttons);
}

fn slot_label(bookmarks: &Bookmarks, index: usize) -> String {
    BookmarkSlot::from_usize(index)
        .ok()
        .and_then(|slot| bookmarks.get(slot))
        .map_or_else(|| "<empty>".to_owned(), |path| path.display().to_string())
}
