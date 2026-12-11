//! Win32 Windows Event Log (`wevtapi`) reader for recent System warnings and errors.

use std::io;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{GetLastError, ERROR_NO_MORE_ITEMS};
use windows_sys::Win32::System::EventLog::{
    EvtClose, EvtFormatMessage, EvtFormatMessageEvent, EvtNext, EvtOpenPublisherMetadata, EvtQuery,
    EvtQueryChannelPath, EvtQueryReverseDirection, EvtRender, EvtRenderEventXml, EVT_HANDLE,
};

mod parse;

use super::nul_terminated;
use parse::{decode_nul_wide, extract_provider};

/// Raw Event Log XML document paired with its optional formatted message.
pub struct RawEvent {
    pub xml: String,
    pub message: String,
}

struct EventHandle(EVT_HANDLE);

impl Drop for EventHandle {
    #[allow(unsafe_code, reason = "EVT_HANDLE requires EvtClose release")]
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: `self.0` was returned by a successful wevtapi call.
            unsafe { EvtClose(self.0) };
        }
    }
}

/// Queries up to `limit` newest Critical, Error, and Warning events from the `System` channel.
pub fn query_system_events(limit: usize) -> io::Result<Vec<RawEvent>> {
    query_events(
        "System",
        "*[System[(Level=1 or Level=2 or Level=3)]]",
        limit,
    )
}

#[allow(unsafe_code, reason = "Windows Event Log has no Rust std API")]
fn query_events(channel: &str, filter: &str, limit: usize) -> io::Result<Vec<RawEvent>> {
    let channel = nul_terminated(channel.as_ref())?;
    let query_text = nul_terminated(filter.as_ref())?;
    let flags = EvtQueryChannelPath | EvtQueryReverseDirection;
    // SAFETY: Both pointers are NUL-terminated UTF-16 buffers.
    let raw_query = unsafe { EvtQuery(0, channel.as_ptr(), query_text.as_ptr(), flags) };
    if raw_query == 0 {
        return Err(io::Error::last_os_error());
    }
    let _query = EventHandle(raw_query);
    read_event_batch(raw_query, limit)
}

#[allow(unsafe_code, reason = "EvtNext fills caller-provided EVT_HANDLE slice")]
fn read_event_batch(query: EVT_HANDLE, limit: usize) -> io::Result<Vec<RawEvent>> {
    let mut events = vec![0_isize; limit];
    let capacity = u32::try_from(events.len()).map_err(io::Error::other)?;
    let mut count: u32 = 0;
    // SAFETY: `events` holds `capacity` writable `EVT_HANDLE` slots.
    let ok = unsafe {
        EvtNext(
            query,
            capacity,
            events.as_mut_ptr(),
            u32::MAX,
            0,
            &raw mut count,
        )
    };
    if ok == 0 {
        // SAFETY: Reads thread-local Win32 last-error code.
        if unsafe { GetLastError() } == ERROR_NO_MORE_ITEMS {
            return Ok(Vec::new());
        }
        return Err(io::Error::last_os_error());
    }
    let taken = usize::try_from(count).unwrap_or(0).min(events.len());
    let handles: Vec<EventHandle> = events.into_iter().take(taken).map(EventHandle).collect();
    handles.iter().map(render_raw_event).collect()
}

fn render_raw_event(event: &EventHandle) -> io::Result<RawEvent> {
    let xml = render_xml(event.0)?;
    let message =
        extract_provider(&xml).map_or_default(|provider| format_message(event.0, &provider));
    Ok(RawEvent { xml, message })
}

#[allow(
    unsafe_code,
    reason = "EvtRender populates caller-allocated UTF-16 buffers"
)]
fn render_xml_call(event: EVT_HANDLE, bytes: u32, ptr: *mut u16, size: &mut u32) -> bool {
    let mut count: u32 = 0;
    // SAFETY: Caller supplies valid output buffer (`null_mut()` when probing `bytes == 0`).
    unsafe {
        EvtRender(
            0,
            event,
            EvtRenderEventXml,
            bytes,
            ptr.cast(),
            size,
            &raw mut count,
        ) != 0
    }
}

fn render_xml(event: EVT_HANDLE) -> io::Result<String> {
    read_wide_output(2, |bytes, buffer, size| {
        render_xml_call(event, bytes, buffer, size)
    })
}

#[allow(
    unsafe_code,
    reason = "EvtOpenPublisherMetadata opens publisher handle for formatting"
)]
fn format_message(event: EVT_HANDLE, provider: &str) -> String {
    let Ok(wide_provider) = nul_terminated(provider.as_ref()) else {
        return String::new();
    };
    // SAFETY: `wide_provider` is a NUL-terminated UTF-16 string.
    let raw_meta = unsafe { EvtOpenPublisherMetadata(0, wide_provider.as_ptr(), null(), 0, 0) };
    if raw_meta == 0 {
        return String::new();
    }
    let meta = EventHandle(raw_meta);
    read_formatted_message(meta.0, event)
}

#[allow(
    unsafe_code,
    reason = "EvtFormatMessage populates caller-allocated UTF-16 buffers"
)]
fn format_msg_call(
    meta: EVT_HANDLE,
    event: EVT_HANDLE,
    cap: u32,
    ptr: *mut u16,
    size: &mut u32,
) -> bool {
    // SAFETY: Caller supplies valid output buffer (`null_mut()` when probing `cap == 0`).
    unsafe {
        EvtFormatMessage(
            meta,
            event,
            0,
            0,
            null(),
            EvtFormatMessageEvent,
            cap,
            ptr,
            size,
        ) != 0
    }
}

fn read_formatted_message(meta: EVT_HANDLE, event: EVT_HANDLE) -> String {
    read_wide_output(1, |chars, buffer, size| {
        format_msg_call(meta, event, chars, buffer, size)
    })
    .unwrap_or_default()
}

// EvtRender reports bytes, and EvtFormatMessage reports UTF-16 code units.
fn read_wide_output(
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

#[cfg(test)]
mod tests;
