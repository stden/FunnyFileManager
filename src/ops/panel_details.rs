//! Capture metadata for extended panel views outside rendering.

use std::{collections::BTreeMap, fs, io, path::Path};

use crate::models::{DirEntry, Panel, PanelDetails, PanelView};

#[cfg(windows)]
pub mod windows;

pub fn set_view(panel: &mut Panel, view: PanelView) -> io::Result<()> {
    panel.details = details_for(
        &panel.path,
        panel.entries.iter(),
        view,
        panel.active_description_names(),
    )?;
    panel.view = view;
    Ok(())
}

/// Capture view-specific details before mutating the panel snapshot.
pub(super) fn details_for<'a>(
    path: &Path,
    entries: impl IntoIterator<Item = &'a DirEntry>,
    view: PanelView,
    description_names: &[String],
) -> io::Result<PanelDetails> {
    let mut details = PanelDetails::default();
    match view {
        PanelView::Descriptions | PanelView::LongDescriptions => {
            details.descriptions = crate::description::try_read(path, description_names)?
                .into_iter()
                .collect();
        }
        PanelView::Owners => {
            details.owners = collect_owners(path, entries)?;
        }
        PanelView::Links => {
            details.links = collect_links(path, entries, |entry| fs::symlink_metadata(entry));
        }
        PanelView::Brief
        | PanelView::Medium
        | PanelView::Full
        | PanelView::Wide
        | PanelView::Detailed
        | PanelView::Alternative => {}
    }
    Ok(details)
}

#[cfg(windows)]
fn collect_owners<'a>(
    path: &Path,
    _entries: impl IntoIterator<Item = &'a DirEntry>,
) -> io::Result<BTreeMap<String, String>> {
    windows::owners(path)
}

#[cfg(unix)]
#[expect(
    clippy::unnecessary_wraps,
    reason = "matches the fallible Windows ACL lookup signature"
)]
fn collect_owners<'a>(
    path: &Path,
    entries: impl IntoIterator<Item = &'a DirEntry>,
) -> io::Result<BTreeMap<String, String>> {
    let mut owners = BTreeMap::new();
    let mut names = crate::directory::owner::Owners::default();
    for entry in entries {
        let entry_path = path.join(entry.disk_name());
        if let Ok(metadata) = fs::symlink_metadata(&entry_path) {
            let owner = names.user_and_group(&metadata).unwrap_or_default();
            owners.insert(entry.name.clone(), owner);
        }
    }
    Ok(owners)
}

/// `lstat` answers what a row does not; it is a parameter so a test can count.
fn collect_links<'a>(
    path: &Path,
    entries: impl IntoIterator<Item = &'a DirEntry>,
    mut lstat: impl FnMut(&Path) -> io::Result<fs::Metadata>,
) -> BTreeMap<String, String> {
    let mut column = BTreeMap::new();
    for entry in entries {
        if let Some(text) = entry_links(path, entry, &mut lstat) {
            column.insert(entry.name.clone(), text);
        }
    }
    column
}

fn entry_links(
    path: &Path,
    entry: &DirEntry,
    lstat: &mut impl FnMut(&Path) -> io::Result<fs::Metadata>,
) -> Option<String> {
    #[cfg(unix)]
    if let Some(text) = listed_links(path, entry) {
        return Some(text);
    }
    let entry_path = path.join(entry.disk_name());
    #[cfg(windows)]
    if entry.kind == crate::values::entry::EntryKind::File {
        if let Some(count) = windows::plain_file_links(&entry_path) {
            return Some(count);
        }
    }
    let metadata = lstat(&entry_path).ok()?;
    Some(links(&entry_path, &metadata))
}

/// The column from what the listing already read: a link needs only its
/// target, anything else only the count it was listed with. `None` where the
/// row carries no count, as `..` does not.
#[cfg(unix)]
fn listed_links(path: &Path, entry: &DirEntry) -> Option<String> {
    if entry.kind.is_symlink() {
        let target = fs::read_link(path.join(entry.disk_name())).ok()?;
        return Some(link_target(&target));
    }
    (entry.links > 0).then(|| entry.links.to_string())
}

fn link_target(target: &Path) -> String {
    format!("→ {}", target.display())
}

fn links(path: &Path, metadata: &fs::Metadata) -> String {
    if let Ok(target) = fs::read_link(path) {
        return link_target(&target);
    }
    link_count(path, metadata)
}

#[cfg(unix)]
fn link_count(_path: &Path, metadata: &fs::Metadata) -> String {
    use std::os::unix::fs::MetadataExt;
    metadata.nlink().to_string()
}

#[cfg(windows)]
fn link_count(path: &Path, _metadata: &fs::Metadata) -> String {
    windows::link_count(path)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_missing;
#[cfg(all(test, unix))]
mod tests_syscalls;
