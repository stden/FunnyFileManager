//! Purpose: Rendering tests for the Windows open-source alternatives dialog screens.

use tempfile::TempDir;

use crate::models::win_foss::{classify, AppName, AppSource, FossFilter, InstalledApp};
use crate::models::{App, Overlay, Panel, RowMotion};
use crate::ops::win_foss::{
    back_to_list, cycle_filter, move_cursor, open_detail, open_with, request_install,
};
use crate::ui::overlays::render_overlay_text as render_text;

fn item(name: &str, source: AppSource) -> InstalledApp {
    InstalledApp {
        name: AppName::new(name).expect("name"),
        version: Some("2.0".to_owned()),
        publisher: Some("Vendor".to_owned()),
        source,
        status: classify(name),
    }
}

fn app_with(items: Vec<InstalledApp>) -> (TempDir, App) {
    let temp = TempDir::new().expect("temp");
    let panel = Panel::from_entries(temp.path().to_path_buf(), Vec::new());
    let mut app = App::with_panels(panel.clone(), panel);
    open_with(&mut app, items);
    (temp, app)
}

#[test]
fn renders_list_filters_and_empty_state() {
    let (_temp, mut app) = app_with(vec![
        item("Microsoft Edge", AppSource::Registry),
        item("Far Manager 3", AppSource::Registry),
        item("Vulkan Runtime", AppSource::Registry),
    ]);
    let list_text = render_text(&mut app);
    for needle in [
        "Windows OpenSource Alternatives",
        "3 apps scanned: 1 replaceable with FOSS, 1 already OSS, 1 other",
        "Filter: Replaceable",
        "> [FOSS?] Microsoft Edge -> Mozilla Firefox",
        "Details",
        "Filter",
        "Install",
        "Export",
        "Close",
    ] {
        assert!(list_text.contains(needle), "missing {needle}: {list_text}");
    }

    cycle_filter(&mut app);
    cycle_filter(&mut app);
    let all_text = render_text(&mut app);
    assert!(all_text.contains("[OSS] Far Manager 3"));
    assert!(all_text.contains("[Other] Vulkan Runtime"));

    if let Overlay::WinFoss(dialog) = &mut app.overlay {
        dialog.apps.retain(|entry| !entry.status.tag().eq("FOSS?"));
        dialog.filter = FossFilter::Replaceable;
    }
    assert!(render_text(&mut app).contains("No installed apps match this filter"));
}

#[test]
fn renders_detail_and_confirm_modals() {
    let (_temp, mut app) = app_with(vec![item("Microsoft Edge", AppSource::Registry)]);
    open_detail(&mut app);
    let detail_text = render_text(&mut app);
    assert!(detail_text.contains("Primary FOSS (Browser): Mozilla Firefox"));
    assert!(detail_text.contains("winget install --id Mozilla.Firefox -e"));
    assert!(detail_text.contains("Alternative: LibreWolf"));
    assert!(detail_text.contains("Install (winget)"));

    request_install(&mut app);
    let confirm_text = render_text(&mut app);
    assert!(confirm_text.contains("Install OpenSource Alternative"));
    assert!(confirm_text.contains("Install OpenSource alternative Mozilla Firefox (MPL-2.0)?"));
    assert!(confirm_text.contains("Replaces: Microsoft Edge"));
}

#[test]
fn renders_detail_without_winget_for_oss_and_other_items() {
    let (_temp, mut app) = app_with(vec![
        item("SumatraPDF", AppSource::Registry),
        item("NVIDIA PhysX", AppSource::Registry),
    ]);
    open_detail(&mut app);
    let oss_detail = render_text(&mut app);
    assert!(oss_detail.contains("Already OpenSource (GPL-3.0)"));
    assert!(!oss_detail.contains("Install (winget)"));

    back_to_list(&mut app);
    move_cursor(&mut app, RowMotion::Next);
    open_detail(&mut app);
    let other_detail = render_text(&mut app);
    assert!(other_detail.contains("Runtime / driver"));
}

#[test]
fn detail_explains_manual_installs_and_omits_a_missing_alternative() {
    let (_temp, mut app) = app_with(vec![item("Zoom Workplace", AppSource::Registry)]);
    open_detail(&mut app);
    let manual = render_text(&mut app);
    assert!(manual.contains("Install: manual / web install (Jitsi Meet)"));
    assert!(!manual.contains("Install (winget)"));

    let (_temp, mut app) = app_with(vec![item("Microsoft Outlook", AppSource::Registry)]);
    open_detail(&mut app);
    let single = render_text(&mut app);
    assert!(single.contains("Primary FOSS (Email)"));
    assert!(!single.contains("Alternative:"));
}

#[test]
fn detail_without_a_selected_app_draws_no_dialog() {
    let (_temp, mut app) = app_with(vec![item("Microsoft Edge", AppSource::Registry)]);
    open_detail(&mut app);
    if let Overlay::WinFoss(dialog) = &mut app.overlay {
        dialog.apps.clear();
    }
    let text = render_text(&mut app);
    assert!(!text.contains("Application:"));
    assert!(!text.contains("Back"));
}
