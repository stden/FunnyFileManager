//! Purpose: Cancellation tests for merging entries into an existing directory.

use super::*;
use crate::{
    copy::{CopyPrompt, ExistingFiles},
    ops,
    status::Status,
};
use std::{fs, path::Path};

#[test]
fn a_cancelled_merge_keeps_the_entries_it_has_not_reached() -> io::Result<()> {
    let source = tempfile::tempdir()?;
    let destination = tempfile::tempdir()?;
    let file = source.path().join("file.bin");
    fs::write(&file, b"original")?;
    let mut settings = CopyPrompt::for_purpose(Purpose::Move, "folder", destination.path());
    settings.existing = ExistingFiles::Overwrite;
    let _cancellation = progress::transfer_scope(Some(Arc::new(AtomicBool::new(true))));

    let outcome =
        super::super::super::merge::merge_into(source.path(), destination.path(), &settings);

    assert!(progress::is_transfer_cancellation(
        &outcome.expect_err("cancelled merge")
    ));
    assert_eq!(fs::read(file)?, b"original");
    assert!(!destination.path().join("file.bin").exists());
    Ok(())
}

#[test]
fn a_merge_cancelled_after_one_child_reports_the_partial_folder() -> io::Result<()> {
    let source = tempfile::tempdir()?;
    let destination = tempfile::tempdir()?;
    let from = source.path().join("folder");
    let to = destination.path().join("folder");
    fs::create_dir(&from)?;
    fs::create_dir(&to)?;
    for name in ["first", "second"] {
        fs::write(from.join(name), name)?;
    }
    let status = cancel_after_first_child(source.path(), destination.path());

    assert_eq!(fs::read_dir(to)?.count(), 1);
    assert_eq!(fs::read_dir(from)?.count(), 2);
    assert_eq!(
        status.to_string(),
        "Copy cancelled (0 selected items completed, current folder partially transferred)"
    );
    assert_eq!(
        super::super::super::merge::PartialMerge.to_string(),
        "transfer cancelled after publishing part of the folder"
    );
    Ok(())
}

fn cancel_after_first_child(source: &Path, destination: &Path) -> Status {
    let mut app = super::super::super::tests_progress::app_on(source, "folder", destination);
    let mut settings = CopyPrompt::new("folder", destination);
    settings.existing = ExistingFiles::Overwrite;
    let flag = Arc::new(AtomicBool::new(false));
    let _scope = progress::transfer_scope(Some(Arc::clone(&flag)));
    let _painter = progress::install_with(
        Box::new(CancelWhen {
            flag,
            ready: |snapshot| snapshot.done.files > 0,
        }),
        Duration::ZERO,
    );

    ops::copy_with(&mut app, &settings);
    app.status
}
