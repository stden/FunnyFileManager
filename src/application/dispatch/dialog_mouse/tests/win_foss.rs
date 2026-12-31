//! Purpose: Exercise mouse row and button mappings for the Windows open-source overlay.

use super::*;
use crate::models::win_foss::{classify, AppName, AppSource, InstalledApp, WinFossMode};
use crate::models::WinFossDialog;
use crate::ops::win_foss;

fn sample_apps() -> Vec<InstalledApp> {
    ["Microsoft Edge", "WinRAR", "SumatraPDF"]
        .into_iter()
        .map(|name| InstalledApp {
            name: AppName::new(name).expect("name"),
            version: Some("1.0".to_owned()),
            publisher: None,
            source: AppSource::Registry,
            status: classify(name),
        })
        .collect()
}

fn dialog(app: &App) -> &WinFossDialog {
    let Overlay::WinFoss(dialog) = &app.overlay else {
        panic!("WinFoss dialog should be open");
    };
    dialog
}

#[test]
fn clicking_rows_selects_and_second_click_opens_detail_while_headers_are_inert() {
    let mut app = App::new().expect("app");
    win_foss::open_with(&mut app, sample_apps());
    for header_or_oob in [0, 2, 12, usize::MAX] {
        assert!(click_dialog_row(&mut app, header_or_oob).is_none());
        assert_eq!(dialog(&app).cursor.index(), 0);
    }

    // Body row 4 is visible item 1 (header is rows 0..3).
    assert!(click_dialog_row(&mut app, 4).is_none());
    assert_eq!(dialog(&app).cursor.index(), 1);
    assert_eq!(
        dialog(&app).selected_app().map(|a| a.name.as_str()),
        Some("WinRAR")
    );

    // Second click on active row returns Enter to open details.
    assert_eq!(
        click_dialog_row(&mut app, 4),
        Some(KeyEvent::from(KeyCode::Enter))
    );
}

#[test]
fn button_clicks_map_across_list_detail_and_confirm_modes() {
    let mut app = App::new().expect("app");
    win_foss::open_with(&mut app, sample_apps());
    for (index, expected) in [
        (0, KeyCode::Enter),
        (1, KeyCode::Tab),
        (2, KeyCode::Char('i')),
        (3, KeyCode::Char('e')),
        (4, KeyCode::Esc),
    ] {
        assert_eq!(code(&mut app, index), expected);
    }

    win_foss::open_detail(&mut app);
    assert_eq!(code(&mut app, 0), KeyCode::Char('i'));
    assert_eq!(code(&mut app, 1), KeyCode::Esc);
    assert_eq!(click_dialog_row(&mut app, 4), None);
    assert_eq!(dialog(&app).cursor.index(), 0);

    win_foss::request_install(&mut app);
    assert!(matches!(
        dialog(&app).mode,
        WinFossMode::ConfirmInstall { .. }
    ));
    assert_eq!(code(&mut app, 0), KeyCode::Char('y'));
    assert_eq!(code(&mut app, 1), KeyCode::Char('n'));
}
