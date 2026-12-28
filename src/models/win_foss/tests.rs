//! Purpose: Unit tests for `win_foss` domain types, classifiers, and dialog state.

mod labels;

use super::*;

#[test]
fn replacement_rule_preserves_manual_and_installable_options() {
    let manual = catalog_alts::alt("Manual", "MIT", "", "Download");
    let packaged = catalog_alts::alt("Packaged", "GPL", "Example.Tool", "");
    let rule = catalog::rule(
        oss_rules::NameMatch::Contains("editor"),
        AppCategory::Developer,
        manual,
        Some(packaged),
    );
    assert_eq!(rule.found.category, AppCategory::Developer);
    assert_eq!(rule.found.primary.winget_id, None);
    assert_eq!(
        rule.found.secondary.and_then(|alt| alt.winget_id),
        Some(WingetPackageId::new("Example.Tool"))
    );
}

fn app(name: &str, source: AppSource) -> InstalledApp {
    InstalledApp {
        name: AppName::new(name).expect("non-empty name"),
        version: Some("1.0".to_owned()),
        publisher: Some("Vendor".to_owned()),
        source,
        status: classify(name),
    }
}

#[test]
fn value_newtypes_and_status_helpers_enforce_invariants() {
    assert!(AppName::new("  ").is_none());
    let name = AppName::new("  Edge ").expect("trimmed");
    assert_eq!(name.as_str(), "Edge");
    assert_eq!(name.to_string(), "Edge");

    let id = WingetPackageId::new("Mozilla.Firefox");
    assert_eq!(id.as_str(), "Mozilla.Firefox");
    assert_eq!(id.to_string(), "Mozilla.Firefox");
    assert_eq!(
        id.install_command(),
        "winget install --id Mozilla.Firefox -e"
    );

    assert_eq!(AppSource::Registry.label(), "Desktop");
    assert_eq!(AppSource::StoreApp.label(), "Store");
    assert_eq!(AppCategory::AiTools.label(), "AI Tools");
    assert_eq!(AppCategory::CloudSync.label(), "Cloud & Sync");
    assert_eq!(AppCategory::Office.label(), "Office & PDF");
}

#[test]
fn classify_extracts_office_replacements() {
    let AppStatus::Replaceable(found) = classify("Microsoft 365 Apps for enterprise - en-us")
    else {
        panic!("expected Replaceable for Microsoft 365");
    };
    assert_eq!(found.category, AppCategory::Office);
    assert_eq!(found.primary.name, "LibreOffice");
    assert_eq!(
        found.primary.winget_id.map(WingetPackageId::as_str),
        Some("TheDocumentFoundation.LibreOffice")
    );
    assert_eq!(
        found.secondary.map(|s| s.name),
        Some("ONLYOFFICE Desktop Editors")
    );
}

#[test]
fn classify_maps_proprietary_categories_and_unknowns() {
    for (name, expected_cat) in [
        ("Microsoft Edge", AppCategory::Browser),
        ("Comet", AppCategory::Browser),
        ("Microsoft OneDrive", AppCategory::CloudSync),
        ("Microsoft Outlook", AppCategory::Email),
        ("Zoom Workplace", AppCategory::ChatAndVideo),
        ("WhatsApp", AppCategory::ChatAndVideo),
        ("Microsoft Visual Studio Code", AppCategory::Developer),
        ("Antigravity", AppCategory::AiTools),
        ("Claude", AppCategory::AiTools),
        ("Windows Notepad", AppCategory::Utilities),
        ("WinRAR 7.0", AppCategory::Utilities),
        ("Docker Desktop", AppCategory::Developer),
    ] {
        let status = classify(name);
        assert_eq!(status.tag(), "FOSS?", "{name}");
        assert_eq!(status.rank(), 0, "{name}");
        assert_eq!(status.category(), Some(expected_cat), "{name}");
    }
    let unknown = classify("ASP.NET Core Runtime 8.0");
    assert_eq!(unknown.tag(), "Other");
    assert_eq!(unknown.rank(), 2);
    assert_eq!(unknown.category(), None);
}

#[test]
fn classify_recognizes_already_open_source_software() {
    for (oss_name, expected_cat) in [
        ("VSCodium", AppCategory::Developer),
        ("Notepad++ (64-bit x64)", AppCategory::Utilities),
        ("Far Manager 3 x64", AppCategory::Utilities),
        ("Git version 2.56.1", AppCategory::Developer),
        ("GitHub CLI", AppCategory::Developer),
        ("SumatraPDF", AppCategory::Office),
        ("WinDirStat 2.9.3", AppCategory::Utilities),
        ("Codex CLI", AppCategory::AiTools),
        ("LibreOffice 25.2", AppCategory::Office),
    ] {
        let status = classify(oss_name);
        assert_eq!(status.tag(), "OSS", "{oss_name}");
        assert_eq!(status.rank(), 1, "{oss_name}");
        assert_eq!(status.category(), Some(expected_cat), "{oss_name}");
    }
}

#[test]
fn dialog_sorts_filters_and_resolves_install_target() {
    let mut dialog = WinFossDialog::from_apps(vec![
        app("Vulkan Runtime", AppSource::Registry),
        app("SumatraPDF", AppSource::Registry),
        app("Microsoft Edge", AppSource::Registry),
        app("Zoom Workplace", AppSource::Registry),
    ]);
    assert_eq!(dialog.counts.total, 4);
    assert_eq!(dialog.counts.replaceable, 2);
    assert_eq!(dialog.counts.open_source, 1);
    assert_eq!(dialog.counts.other, 1);
    assert_eq!(dialog.filter, FossFilter::Replaceable);
    assert_eq!(
        dialog.selected_app().map(|a| a.name.as_str()),
        Some("Microsoft Edge")
    );
    let target = dialog.selected_install_target().expect("Firefox winget");
    assert_eq!(target.alternative_name, "Mozilla Firefox");
    assert_eq!(target.winget_id.as_str(), "Mozilla.Firefox");

    dialog.move_cursor(RowMotion::Next);
    assert_eq!(
        dialog.selected_app().map(|a| a.name.as_str()),
        Some("Zoom Workplace")
    );
    assert!(dialog.selected_install_target().is_none());
}

#[test]
fn dialog_cycles_filters_moves_cursor_and_rescans() {
    let mut dialog = WinFossDialog::from_apps(vec![
        app("Vulkan Runtime", AppSource::Registry),
        app("SumatraPDF", AppSource::Registry),
        app("Microsoft Edge", AppSource::Registry),
    ]);
    dialog.cycle_filter();
    assert_eq!(dialog.filter, FossFilter::OpenSource);
    assert_eq!(dialog.filter.label(), "OpenSource");
    assert_eq!(dialog.cursor, RowCursor::TOP);
    assert_eq!(
        dialog.selected_app().map(|a| a.name.as_str()),
        Some("SumatraPDF")
    );

    dialog.cycle_filter();
    assert_eq!(dialog.filter, FossFilter::All);
    assert_eq!(dialog.visible_indices().len(), 3);
    dialog.select_visible(2);
    assert_eq!(
        dialog.selected_app().map(|a| a.name.as_str()),
        Some("Vulkan Runtime")
    );
    dialog.cycle_filter();
    assert_eq!(dialog.filter, FossFilter::Replaceable);

    let mut only_other = WinFossDialog::from_apps(vec![app("Vulkan Runtime", AppSource::Registry)]);
    assert_eq!(only_other.filter, FossFilter::All);
    assert_eq!(only_other.visible_window(), 0..1);
    only_other.set_apps(vec![app("Comet", AppSource::Registry)]);
    assert_eq!(only_other.counts.replaceable, 1);
    only_other.move_cursor(RowMotion::Last);
    assert_eq!(only_other.cursor.index(), 0);
}
