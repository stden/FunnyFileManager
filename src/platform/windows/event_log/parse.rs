//! Purpose: Safe XML/UTF-16 parsing helpers for Windows Event Log entries.

use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::ptr::null_mut;

pub(super) fn extract_provider(xml: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    let system = doc
        .root_element()
        .children()
        .find(|node| node.is_element() && node.tag_name().name() == "System")?;
    system
        .children()
        .find(|node| node.is_element() && node.tag_name().name() == "Provider")?
        .attribute("Name")
        .map(ToOwned::to_owned)
}

pub(super) fn decode_nul_wide(buffer: &[u16]) -> String {
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    OsString::from_wide(buffer.get(..end).unwrap_or(buffer))
        .to_string_lossy()
        .into_owned()
}

pub(super) fn collect_batches<H, E>(
    limit: usize,
    mut next_batch: impl FnMut(usize) -> Result<Vec<H>, E>,
    mut render: impl FnMut(&H) -> Option<super::RawEvent>,
) -> Result<Vec<super::RawEvent>, E> {
    let mut out = Vec::with_capacity(limit.min(64));
    while out.len() < limit {
        let remaining = (limit - out.len()).min(64);
        let batch = next_batch(remaining)?;
        if batch.is_empty() {
            break;
        }
        for handle in batch {
            if out.len() == limit {
                break;
            }
            if let Some(raw) = render(&handle) {
                out.push(raw);
            }
        }
    }
    Ok(out)
}

// EvtRender reports bytes, and EvtFormatMessage reports UTF-16 code units.
pub(super) fn read_wide_output(
    units_per_word: u32,
    mut read: impl FnMut(u32, *mut u16, &mut u32) -> bool,
) -> io::Result<String> {
    let mut size = 0;
    read(0, null_mut(), &mut size);
    if size == 0 {
        return Err(io::Error::last_os_error());
    }
    let words = usize::try_from(size.div_ceil(units_per_word)).map_err(io::Error::other)?;
    let mut buffer = vec![0_u16; words];
    if !read(size, buffer.as_mut_ptr(), &mut size) {
        return Err(io::Error::last_os_error());
    }
    Ok(decode_nul_wide(&buffer))
}
