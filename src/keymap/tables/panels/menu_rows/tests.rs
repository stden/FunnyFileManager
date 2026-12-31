//! Purpose: an Options page's row — no key, Far's command, and the title
//! its dialog shows as the summary.

use super::*;
use crate::keymap::ActionName;

#[test]
fn a_page_is_a_keyless_far_command_under_its_dialogs_title() {
    let colors = page("settings_colors", Page::Colors);
    assert_eq!(colors.name, ActionName::new("settings_colors"));
    assert_eq!(colors.command, Menu(Settings(Page::Colors)));
    assert_eq!(colors.defaults, []);
    assert_eq!(colors.origin, FarNoKey);
    assert_eq!(colors.summary, "Colors");
}

/// Space analysis is a keyless F9 row of this program's own, so the keymap
/// lists it, and a menu row and the keymap can not drift apart.
#[test]
fn space_analysis_is_a_keyless_ffm_row_for_the_commands_menu() {
    let row = KEYLESS
        .rows
        .iter()
        .find(|row| row.name.as_str() == "space_analysis")
        .expect("the keymap lists space_analysis");
    assert_eq!(row.command, Menu(MenuCommand::SpaceAnalysis));
    assert_eq!(row.defaults, []);
    assert_eq!(row.origin, Ffm);
}

#[test]
fn the_cloudflare_dns_row_is_a_keyless_command_of_the_f9_group() {
    let row = KEYLESS
        .rows
        .iter()
        .find(|row| row.command == Menu(MenuCommand::CloudflareDns))
        .expect("the Cloudflare DNS row");
    assert_eq!(row.name, ActionName::new("cloudflare_dns"));
    assert_eq!(row.defaults, []);
    assert_eq!(row.origin, Ffm);
}

#[test]
fn every_page_of_the_options_menu_has_its_row() {
    let pages: Vec<&str> = OPTIONS.rows.iter().map(|row| row.summary).collect();
    assert_eq!(pages.len(), 24);
    assert!(OPTIONS.rows.iter().any(|row| {
        row.name == ActionName::new("settings_font_size")
            && row.command == Menu(Settings(Page::FontSize))
            && row.origin == Ffm
            && row.summary == "Font size"
    }));
    assert_eq!(pages.first(), Some(&Page::System.title()));
    assert_eq!(pages.last(), Some(&Page::Images.title()));
    for row in OPTIONS.rows {
        assert!(row.name.as_str().starts_with("settings_"), "{}", row.name);
        assert!(matches!(row.command, Menu(Settings(_))), "{}", row.name);
    }
}
