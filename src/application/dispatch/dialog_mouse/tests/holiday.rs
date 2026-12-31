//! Purpose: Exercise mouse row and button mappings for the Holiday effects studio modal.

use super::*;
use crate::models::HolidayMode;
use crate::ops::holiday;

#[test]
fn clicking_rows_and_buttons_controls_holiday_studio() {
    let dir = TempDir::new().expect("temp");
    let mut app = app_at(&dir);
    holiday::open(&mut app);

    for (row, ch) in [(0, '1'), (1, '2'), (2, '3'), (3, '4'), (4, '5')] {
        assert_eq!(
            click_dialog_row(&mut app, row),
            Some(KeyEvent::from(KeyCode::Char(ch)))
        );
    }
    assert_eq!(click_dialog_row(&mut app, 99), None);

    assert_eq!(code(&mut app, 0), KeyCode::Char(' '));
    assert_eq!(code(&mut app, 1), KeyCode::Tab);
    assert_eq!(code(&mut app, 2), KeyCode::Enter);

    let mut term = terminal();
    draw(&mut app, &mut term);
    let body = app.dialog_mouse.body.expect("body");
    dispatch_dialog_mouse(
        &mut term,
        &mut app,
        mouse(MouseEventKind::Down(MouseButton::Left), body.x, body.y + 1),
    );
    assert_eq!(app.holiday.mode, HolidayMode::Snowfall);
}
