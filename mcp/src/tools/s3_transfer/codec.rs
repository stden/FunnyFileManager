//! Streaming S3 download bounds and RFC-3986 copy-source percent-encoding.

use crate::conversions::saturating_u64;
use rmcp::ErrorData as McpError;

const HEX_UPPER: [u8; 16] = *b"0123456789ABCDEF";

#[derive(Clone, Copy)]
enum SlashEncoding {
    Encode,
    Preserve,
}

impl SlashEncoding {
    const fn keeps_byte(self, byte: u8) -> bool {
        byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'~')
            || (matches!(self, Self::Preserve) && byte == b'/')
    }
}

/// Validated, RFC-3986 encoded S3 `x-amz-copy-source` header value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CopySource(String);

impl CopySource {
    pub(super) fn parse(bucket: &str, key: &str) -> Result<Self, McpError> {
        if !is_valid_segment(bucket, SlashEncoding::Encode)
            || !is_valid_segment(key, SlashEncoding::Preserve)
        {
            return Err(McpError::invalid_params("invalid source", None));
        }
        let mut encoded = String::with_capacity(bucket.len() + 1 + key.len());
        percent_encode(&mut encoded, bucket, SlashEncoding::Encode);
        encoded.push('/');
        percent_encode(&mut encoded, key, SlashEncoding::Preserve);
        Ok(Self(encoded))
    }

    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_valid_segment(segment: &str, slashes: SlashEncoding) -> bool {
    !segment.is_empty()
        && !segment.chars().any(|c| {
            c.is_control()
                || matches!(c, '?' | '#' | '%')
                || (matches!(slashes, SlashEncoding::Encode) && c == '/')
        })
}

pub(super) async fn collect_bounded_body(
    mut body: aws_sdk_s3::primitives::ByteStream,
    max_bytes: u64,
) -> Result<Vec<u8>, McpError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = body
        .try_next()
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?
    {
        let next_len = saturating_u64(bytes.len()).saturating_add(saturating_u64(chunk.len()));
        if next_len > max_bytes {
            return Err(McpError::invalid_params("Object too large", None));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

fn percent_encode(out: &mut String, segment: &str, slashes: SlashEncoding) {
    for &byte in segment.as_bytes() {
        if slashes.keeps_byte(byte) {
            out.push(char::from(byte));
        } else {
            push_hex_escape(out, byte);
        }
    }
}

fn push_hex_escape(out: &mut String, byte: u8) {
    out.push('%');
    out.push(char::from(
        *HEX_UPPER.get(usize::from(byte >> 4)).unwrap_or(&b'0'),
    ));
    out.push(char::from(
        *HEX_UPPER.get(usize::from(byte & 0x0f)).unwrap_or(&b'0'),
    ));
}
