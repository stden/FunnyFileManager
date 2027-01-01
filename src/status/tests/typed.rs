//! Rendering typed outcomes directly and through the status bar.

use super::*;

fn check<T: std::fmt::Display>(outcome: T, expected: &str)
where
    Status: From<T>,
{
    assert_eq!(outcome.to_string(), expected);
    assert_eq!(Status::from(outcome).to_string(), expected);
}

#[test]
fn path_and_vault_outcomes_match_the_status_bar() {
    check(
        ArchiveStatus::Extracted {
            count: 1,
            destination: "out".into(),
        },
        "Extracted 1 archive to out",
    );
    check(
        BookmarkStatus::Set {
            slot: crate::models::BookmarkSlot::DEFAULT_ZERO,
            path: "home".into(),
        },
        "Bookmark 0 set to home",
    );
    check(DriveStatus::ChangedTo("docs".into()), "Changed to docs");
    check(VaultStatus::Locked, "Vault locked");
}

#[test]
fn partial_failures_keep_the_first_path_and_reason() {
    let failure = || FailedEntry::new("x", &"locked");
    check(
        AttributesStatus::WithErrors {
            count: 1,
            error_count: 1,
            first_error: failure(),
        },
        "Attributes set on 1 object(s), 1 failed: x: locked",
    );
    check(
        WipeStatus::WithErrors {
            count: 1,
            error_count: 1,
            first_error: failure(),
        },
        "Wiped 1 item(s), 1 error(s): x: locked",
    );
}
