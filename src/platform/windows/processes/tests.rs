//! Purpose: Unit tests for Toolhelp32 snapshot and memory query fallbacks.

use windows_sys::Win32::System::Diagnostics::ToolHelp::TH32CS_SNAPMODULE;

use super::*;

#[test]
fn snapshot_and_memory_helpers_handle_invalid_flags_and_null_handles() {
    assert!(open_snapshot(TH32CS_SNAPMODULE, u32::MAX).is_err());
    let mut owners = WinOwnerCache::default();
    let (procs, unreadable) = collect_snapshot_processes(std::ptr::null_mut(), &mut owners);
    assert!(procs.is_empty());
    assert_eq!(unreadable, 0);
    assert!(query_memory(std::ptr::null_mut()).is_none());
}

#[test]
fn growing_utf16_buffer_retries_until_fit_and_respects_cap_and_other_errors() {
    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_INSUFFICIENT_BUFFER};

    let long = "a".repeat(20);
    let found = read_growing_utf16(8, 32, |buf, len| {
        if buf.len() <= long.len() {
            return (false, ERROR_INSUFFICIENT_BUFFER);
        }
        let wide: Vec<u16> = long.encode_utf16().collect();
        buf[..wide.len()].copy_from_slice(&wide);
        *len = u32::try_from(wide.len()).unwrap();
        (true, 0)
    });
    assert_eq!(found, Some(long));
    assert_eq!(
        read_growing_utf16(8, 16, |_, _| (false, ERROR_INSUFFICIENT_BUFFER)),
        None
    );
    assert_eq!(
        read_growing_utf16(8, 16, |_, _| (false, ERROR_ACCESS_DENIED)),
        None
    );
}

#[test]
fn image_path_of_a_null_handle_is_unknown() {
    assert_eq!(query_image_path(std::ptr::null_mut()), None);
}
