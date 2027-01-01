//! Purpose: Pin category labels and a stable order for names differing only by case.

use super::*;

#[test]
fn every_category_has_its_display_label() {
    for (category, label) in [
        (AppCategory::Office, "Office & PDF"),
        (AppCategory::Browser, "Browser"),
        (AppCategory::CloudSync, "Cloud & Sync"),
        (AppCategory::Email, "Email"),
        (AppCategory::ChatAndVideo, "Chat & Video"),
        (AppCategory::Developer, "Developer"),
        (AppCategory::AiTools, "AI Tools"),
        (AppCategory::MediaAndGraphics, "Media & Graphics"),
        (AppCategory::NotesAndTasks, "Notes & Tasks"),
        (AppCategory::SystemAndRemote, "System & Remote"),
        (AppCategory::Utilities, "Utilities"),
    ] {
        assert_eq!(category.label(), label);
    }
}

#[test]
fn names_differing_only_by_case_sort_the_same_from_any_order() {
    let names = |first: &str, second: &str| -> Vec<String> {
        WinFossDialog::from_apps(vec![
            app(first, AppSource::Registry),
            app(second, AppSource::StoreApp),
        ])
        .apps
        .iter()
        .map(|entry| entry.name.to_string())
        .collect()
    };
    assert_eq!(names("widget", "Widget"), ["Widget", "widget"]);
    assert_eq!(names("Widget", "widget"), ["Widget", "widget"]);
}
