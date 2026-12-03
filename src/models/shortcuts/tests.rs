//! Unit tests for `ShortcutList` cursor navigation and clamping.

use super::*;

#[test]
fn move_by_moves_cursor_and_clamps_to_valid_slots() {
    let mut list = ShortcutList::default();
    assert_eq!(list.slot(), BookmarkSlot::default());
    list.move_by(3);
    assert_eq!(list.cursor, 3);
    assert_eq!(list.slot(), BookmarkSlot::new(3).expect("slot 3"));
    list.move_by(-10);
    assert_eq!(list.cursor, 0);
    list.select(99);
    assert_eq!(list.cursor, BookmarkSlot::COUNT - 1);
}
