//! Purpose: metadata of one path over the control connection (`MLST`), so that
//! every upload does not enumerate the destination folder.

use super::{argument, failed, listing, unsupported, FtpFs};
use crate::remote::{stat_by_listing, RemoteError, RemoteMetadata};
use crate::values::{entry::EntryKind, remote_path::RemotePath};
use suppaftp::{FtpError, Status, TlsStream};

impl<T: TlsStream + Send> FtpFs<T> {
    /// A plain file or a missing name is taken from `MLST`. Anything else — a
    /// folder or a link, whose `MLST` may describe the link's target and would
    /// let a removal walk into it — and a server without `MLST` are answered
    /// by the parent's listing.
    pub(super) fn stat_one(&mut self, path: &RemotePath) -> Result<RemoteMetadata, RemoteError> {
        match self.plain_file_by_mlst(path)? {
            Some(facts) => Ok(facts),
            None => stat_by_listing(self, path),
        }
    }

    /// `None` when `MLST` cannot settle the question.
    fn plain_file_by_mlst(
        &mut self,
        path: &RemotePath,
    ) -> Result<Option<RemoteMetadata>, RemoteError> {
        if path.parent().is_none() {
            return Ok(None);
        }
        match self.client.mlst(Some(argument(path)?)) {
            Ok(line) => Ok(plain_file(line)),
            Err(FtpError::UnexpectedResponse(reply)) if reply.status == Status::FileUnavailable => {
                Err(RemoteError::NotFound(path.clone()))
            }
            Err(error) if unsupported(&error) || matches!(error, FtpError::BadResponse) => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }
}

fn plain_file(line: String) -> Option<RemoteMetadata> {
    listing::parse(&[line], true)
        .ok()?
        .first()
        .filter(|entry| entry.kind == EntryKind::File)
        .map(RemoteMetadata::from_entry)
}
