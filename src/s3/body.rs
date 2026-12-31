//! Purpose: Read an object's body without holding more of it than the caller allows.

use aws_sdk_s3::primitives::{ByteStream, ByteStreamError};

/// The whole `body`, or `None` as soon as it passes `max_bytes`: a server may
/// not say how long the object is, or may send more than it said.
pub(super) async fn read_limited(
    mut body: ByteStream,
    max_bytes: u64,
) -> Result<Option<Vec<u8>>, ByteStreamError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = body.try_next().await? {
        let length = u64::try_from(bytes.len() + chunk.len()).unwrap_or(u64::MAX);
        if length > max_bytes {
            return Ok(None);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests;
