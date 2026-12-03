//! The binding factories preserve slot numbers and resolve an out-of-range slot.

use super::*;

#[test]
fn binding_rows_keep_the_slot_and_action() {
    for number in 0..10 {
        let expected = BookmarkSlot::new(number).unwrap();
        assert_eq!(
            set_row("set", number, &[]).command,
            Action::BookmarkSet(expected)
        );
        assert_eq!(
            go_row("go", number, &[]).command,
            Action::BookmarkGo(expected)
        );
    }
    assert_eq!(slot(10), BookmarkSlot::DEFAULT_ZERO);
}
