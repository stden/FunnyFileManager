//! Purpose: Safe XML/UTF-16 parsing helpers for Windows Event Log entries.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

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
