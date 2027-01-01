//! Unit tests: which flush failures are passed over and which stop a move.

use super::*;

fn refused(errno: Errno) -> io::Result<()> {
    Err(errno.into())
}

fn outcome(how: Flush, full: io::Result<()>, plain: Result<(), Errno>) -> Option<i32> {
    flush_with(how, || full, || plain)
        .err()
        .and_then(|error| error.raw_os_error())
}

#[test]
fn only_a_missing_flush_is_passed_over() {
    let failed = Some(Errno::IO.raw_os_error());
    let none = refused(Errno::NOTSUP);
    assert_eq!(outcome(Flush::Drive, Ok(()), Err(Errno::IO)), None);
    assert_eq!(outcome(Flush::Drive, refused(Errno::IO), Ok(())), failed);
    assert_eq!(outcome(Flush::Drive, none, Err(Errno::IO)), failed);
    assert_eq!(outcome(Flush::Entry, Ok(()), Ok(())), None);
    assert_eq!(outcome(Flush::Entry, Ok(()), Err(Errno::INVAL)), None);
    assert_eq!(outcome(Flush::Entry, Ok(()), Err(Errno::IO)), failed);
}

#[test]
fn a_copy_that_cannot_be_opened_is_an_error() {
    let temp = tempfile::TempDir::new().expect("temp");
    let missing = flush(&temp.path().join("missing"), Flush::Entry);
    assert_eq!(
        missing.map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound)
    );
}

#[test]
fn unreadable_source_folder_is_passed_over_when_flushing() -> io::Result<()> {
    let temp = tempfile::TempDir::new()?;
    let (source, copy) = (temp.path().join("source"), temp.path().join("copy"));
    std::fs::write(&source, "not a directory")?;
    std::fs::create_dir(&copy)?;
    sync_copy(&source, &copy)?;
    Ok(())
}
