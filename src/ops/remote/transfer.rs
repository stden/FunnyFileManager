//! Purpose: Local/remote tree transfers preserve the source until the complete copy succeeds.

use crate::models::remote_work::FileLocation;
use crate::models::RemotePath;
use crate::remote::{RemoteError, RemoteLink, RemoteMetadata};
use std::fs;
mod file;
mod location;
mod move_cleanup;
use file::copy_file;
use location::{children, set_created_mode};
pub(super) use location::{chmod, metadata, mkdir};
use move_cleanup::{CopiedEntry, CopiedKind};

pub(super) fn transfer(
    source: &FileLocation,
    destination: &FileLocation,
    moving: bool,
) -> Result<(), RemoteError> {
    reject_inside(source, destination)?;
    if moving {
        source.name()?;
        if let Some((link, from, to)) = same_remote_host(source, destination) {
            return link.lock().rename(from, to);
        }
    }
    if let Some(copy) = copy_tree(source, destination, metadata(source)?, moving)? {
        copy.finish_move(destination)?;
    }
    Ok(())
}

fn copy_tree(
    source: &FileLocation,
    destination: &FileLocation,
    facts: RemoteMetadata,
    moving: bool,
) -> Result<Option<CopiedEntry>, RemoteError> {
    if facts.kind.is_symlink() {
        return Err(RemoteError::Unsupported(
            "copying symbolic links between hosts",
        ));
    }
    let local_id = if moving {
        move_cleanup::local_id(source)?
    } else {
        None
    };
    let mode = facts.mode;
    let kind = if facts.kind.is_dir() {
        CopiedKind::Directory(copy_directory(source, destination, moving)?)
    } else {
        copy_file(source, destination, moving.then_some(facts.size.bytes()))?;
        CopiedKind::File(facts)
    };
    if let Some(mode) = mode {
        set_created_mode(destination, mode)?;
    }
    Ok(moving.then(|| CopiedEntry::new(source, local_id, kind)))
}

fn copy_directory(
    source: &FileLocation,
    destination: &FileLocation,
    moving: bool,
) -> Result<Vec<CopiedEntry>, RemoteError> {
    mkdir(destination)?;
    let mut copied = Vec::new();
    for (name, listed) in children(source)? {
        let src_child = source.child(&name)?;
        let dst_child = destination.child(&name)?;
        // Compare facts from the same metadata query before copying and removing.
        let facts = if moving {
            metadata(&src_child)?
        } else {
            listed
        };
        if let Some(entry) = copy_tree(&src_child, &dst_child, facts, moving)? {
            copied.push(entry);
        }
    }
    Ok(copied)
}

pub(super) fn remove(location: &FileLocation) -> Result<(), RemoteError> {
    location.name()?; // Refuse filesystem roots before any recursive work.
    if let FileLocation::Remote { link, path } = location {
        link.lock().validate_remove(path)?;
    }
    remove_with_facts(location, &metadata(location)?)
}

fn is_real_dir(facts: &RemoteMetadata) -> bool {
    facts.kind.is_dir() && !facts.kind.is_symlink()
}

fn remove_with_facts(location: &FileLocation, facts: &RemoteMetadata) -> Result<(), RemoteError> {
    let real_dir = is_real_dir(facts);
    if real_dir {
        for (name, child_facts) in children(location)? {
            remove_with_facts(&location.child(&name)?, &child_facts)?;
        }
    }
    remove_entry(location, real_dir)
}

fn remove_entry(location: &FileLocation, real_dir: bool) -> Result<(), RemoteError> {
    match location {
        FileLocation::Local(path) if real_dir => fs::remove_dir(path)?,
        FileLocation::Local(path) => fs::remove_file(path)?,
        FileLocation::Remote { link, path } if real_dir => link.lock().rmdir(path)?,
        FileLocation::Remote { link, path } => link.lock().remove_file(path)?,
    }
    Ok(())
}

fn same_remote_host<'a>(
    source: &'a FileLocation,
    destination: &'a FileLocation,
) -> Option<(&'a RemoteLink, &'a RemotePath, &'a RemotePath)> {
    match (source, destination) {
        (
            FileLocation::Remote {
                link: source_link,
                path: source_path,
            },
            FileLocation::Remote {
                link: destination_link,
                path: destination_path,
            },
        ) if source_link == destination_link => Some((source_link, source_path, destination_path)),
        _ => None,
    }
}

fn is_same_or_descendant_remote(from: &RemotePath, to: &RemotePath) -> bool {
    to.as_str()
        .strip_prefix(from.as_str())
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

fn reject_inside(source: &FileLocation, destination: &FileLocation) -> Result<(), RemoteError> {
    let inside = if let Some((_, from, to)) = same_remote_host(source, destination) {
        is_same_or_descendant_remote(from, to)
    } else if let (FileLocation::Local(from), FileLocation::Local(to)) = (source, destination) {
        to.starts_with(from)
    } else {
        false
    };
    if inside {
        return Err(RemoteError::InvalidInput(
            "cannot copy or move an item into itself",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
