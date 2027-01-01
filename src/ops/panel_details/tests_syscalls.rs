//! Purpose: the Links view asks the disk only what the listing did not.

use super::*;
use tempfile::TempDir;

#[test]
fn the_links_view_does_not_query_rows_the_listing_already_answered() -> io::Result<()> {
    // `..` must be this test's own: others keep adding folders to the shared one.
    let temp = TempDir::new()?;
    let directory = temp.path().join("listed");
    fs::create_dir(&directory)?;
    let first = directory.join("first");
    fs::write(&first, "x")?;
    fs::hard_link(&first, directory.join("second"))?;
    fs::create_dir(directory.join("folder"))?;
    std::os::unix::fs::symlink("first", directory.join("link"))?;
    let panel = Panel::new(directory.clone())?;

    let mut queried = Vec::new();
    let column = collect_links(&panel.path, &panel.entries, |entry| {
        queried.push(entry.file_name().map(ToOwned::to_owned));
        fs::symlink_metadata(entry)
    });

    // Only `..`, which the listing builds without a link count.
    assert!(queried.len() <= 1, "queried: {queried:?}");
    assert_eq!(column["first"], "2");
    assert_eq!(column["second"], "2");
    assert_eq!(column["link"], "→ first");
    for name in ["folder", ".."] {
        let path = directory.join(name);
        assert_eq!(column[name], links(&path, &fs::symlink_metadata(&path)?));
    }
    Ok(())
}

#[test]
fn a_row_that_does_not_know_it_is_a_link_is_looked_at_on_disk() -> io::Result<()> {
    let directory = TempDir::new()?;
    std::os::unix::fs::symlink("first", directory.path().join("link"))?;
    let unknown = DirEntry {
        name: "link".to_owned(),
        ..DirEntry::default()
    };
    let column = collect_links(directory.path(), [&unknown], |entry| {
        fs::symlink_metadata(entry)
    });
    assert_eq!(column["link"], "→ first");
    Ok(())
}
