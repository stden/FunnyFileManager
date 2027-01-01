//! Purpose: Survive missing registry tools, lookalike values, and duplicate registrations.

use std::io;

use super::super::backend::scan_with;
use super::super::parse::{build_inventory, parse_uninstall_registry};
use super::super::tests_parse::output;

const EDGE_KEY: &str = "HKEY_LOCAL_MACHINE\\Uninstall\\Edge\n";

#[test]
fn unavailable_or_failing_registry_queries_yield_an_empty_inventory() {
    let listing = format!("{EDGE_KEY}    DisplayName    REG_SZ    Microsoft Edge\n");
    assert_eq!(scan_with(&|_, _| Err(io::ErrorKind::NotFound.into())), []);
    assert_eq!(scan_with(&|_, _| Ok(output(1, &listing, "denied"))), []);
}

#[test]
fn type_names_inside_other_words_are_not_registry_values() {
    let glued =
        format!("{EDGE_KEY}    DisplayNameREG_SZ    Fake\n    DisplayName    REG_SZX    Fake\n");
    assert_eq!(parse_uninstall_registry(&glued), []);
}

#[test]
fn duplicate_registrations_keep_the_first_metadata_and_fill_gaps() {
    let entry = |version: &str, publisher: &str| {
        format!("{EDGE_KEY}    DisplayName    REG_SZ    Microsoft Edge\n    DisplayVersion    REG_SZ    {version}\n    Publisher    REG_SZ    {publisher}\n")
    };
    let raw = [
        entry("1.0", ""),
        entry("2.0", "Microsoft"),
        entry("3.0", "Other"),
    ]
    .concat();
    let apps = build_inventory(parse_uninstall_registry(&raw));
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].version.as_deref(), Some("1.0"));
    assert_eq!(apps[0].publisher.as_deref(), Some("Microsoft"));
}

#[cfg(windows)]
#[test]
fn live_winget_runner_reports_its_version_or_a_missing_tool() {
    match super::super::backend::run_winget("winget.exe", &["--version"]) {
        Ok(out) => {
            assert!(out.status.success());
            assert!(String::from_utf8_lossy(&out.stdout).trim().starts_with('v'));
        }
        Err(error) => assert_eq!(error.kind(), io::ErrorKind::NotFound),
    }
}
