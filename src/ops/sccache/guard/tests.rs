//! Purpose: Check descriptor guards shared with the std-only cache utility.
use super::Directory;
use std::fs;
use std::io;

#[cfg(unix)]
#[test]
fn an_unlinked_handle_has_no_cache_identity() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("ffm-unlinked-{}", std::process::id()));
    let file = fs::File::create_new(&path)?;
    fs::remove_file(&path)?;
    assert!(super::identity(&file.metadata()?).is_err());
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn opening_a_different_directory_than_the_one_inspected_is_refused() -> io::Result<()> {
    let dir = std::env::temp_dir().canonicalize()?;
    let parent = dir.parent().unwrap();
    assert!(Directory::new(&dir, &fs::metadata(parent)?).is_err());
    Ok(())
}

#[test]
fn invalid_bucket_names_are_reported_as_errors() -> io::Result<()> {
    let dir = std::env::temp_dir().canonicalize()?;
    let opened = Directory::new(&dir, &fs::metadata(&dir)?)?;
    assert!(opened.bucket('\0').is_err());
    Ok(())
}
