//! Purpose: Remove only the source entries confirmed by a completed cross-endpoint copy.

use super::{metadata, remove_entry};
use crate::models::remote_work::FileLocation;
use crate::models::{EntryKind, Modified};
use crate::remote::{RemoteError, RemoteMetadata};

pub(super) struct CopiedEntry {
    source: FileLocation,
    local_id: Option<file_id::FileId>,
    kind: CopiedKind,
}

pub(super) enum CopiedKind {
    Directory(Vec<CopiedEntry>),
    File(RemoteMetadata),
}

impl CopiedEntry {
    pub(super) fn new(
        source: &FileLocation,
        local_id: Option<file_id::FileId>,
        kind: CopiedKind,
    ) -> Self {
        Self {
            source: source.clone(),
            local_id,
            kind,
        }
    }

    pub(super) fn finish_move(self, destination: &FileLocation) -> Result<(), RemoteError> {
        let mut retained = None;
        self.remove(&mut retained);
        match retained {
            None => Ok(()),
            Some((source, reason)) => Err(RemoteError::MoveIncomplete {
                destination: destination.label(),
                source: source.label(),
                reason: Box::new(reason),
            }),
        }
    }

    fn remove(self, retained: &mut Option<(FileLocation, RemoteError)>) {
        let Self {
            source,
            local_id: expected_id,
            kind,
        } = self;
        if let Err(error) = kind.remove(&source, expected_id, retained) {
            retained.get_or_insert((source, error));
        }
    }
}

impl CopiedKind {
    fn remove(
        self,
        source: &FileLocation,
        expected_id: Option<file_id::FileId>,
        retained: &mut Option<(FileLocation, RemoteError)>,
    ) -> Result<(), RemoteError> {
        let current = metadata(source)?;
        if current.kind != self.entry_kind() || local_id(source)? != expected_id {
            return Err(RemoteError::Failed(
                "the source entry was replaced while copying",
            ));
        }
        match self {
            Self::Directory(children) => {
                for child in children {
                    child.remove(retained);
                }
                // Removing an empty directory never removes newly added entries.
                remove_entry(source, true)
            }
            Self::File(expected) => remove_file(source, &expected, &current),
        }
    }

    fn entry_kind(&self) -> EntryKind {
        match self {
            Self::Directory(_) => EntryKind::Directory,
            Self::File(expected) => expected.kind,
        }
    }
}

fn remove_file(
    source: &FileLocation,
    expected: &RemoteMetadata,
    current: &RemoteMetadata,
) -> Result<(), RemoteError> {
    if expected.modified == Modified::UNKNOWN {
        return Err(RemoteError::Failed(
            "the source does not report a modification time",
        ));
    }
    if current != expected {
        return Err(RemoteError::Failed("the source file changed while copying"));
    }
    remove_entry(source, false)
}

pub(super) fn local_id(source: &FileLocation) -> Result<Option<file_id::FileId>, RemoteError> {
    match source {
        FileLocation::Local(path) => Ok(Some(file_id::get_file_id(path)?)),
        FileLocation::Remote { .. } => Ok(None),
    }
}
