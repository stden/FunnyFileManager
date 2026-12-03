//! Win32 reparse-point probe so uninstalled Store `AppExecLink` python stubs are skipped.

use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::Ioctl::FSCTL_GET_REPARSE_POINT;
use windows_sys::Win32::System::IO::DeviceIoControl;

use super::nul_terminated;
use crate::platform::windows_parse::is_uninstalled_appexeclink;

const MAX_REPARSE_BUFFER: usize = 16 * 1024;

/// Returns `true` when `path` is a file that can be launched without opening
/// Microsoft Store's uninstalled Python redirector placeholder.
pub fn is_runnable_executable(path: &Path) -> bool {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return false;
    };
    if (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) == 0 {
        return metadata.is_file();
    }
    path.is_file() && supported_link(path)
}

fn supported_link(path: &Path) -> bool {
    read_reparse_buffer(path).is_none_or(|buffer| !is_uninstalled_appexeclink(&buffer))
}

#[allow(
    unsafe_code,
    reason = "Win32 FSCTL_GET_REPARSE_POINT is the only API exposing Store AppExecLink targets"
)]
fn read_reparse_buffer(path: &Path) -> Option<Vec<u8>> {
    let wide = nul_terminated(path.as_os_str()).ok()?;
    let flags = FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS;
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    // SAFETY: `wide` is NUL-terminated for the duration of the call.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            0,
            share,
            null_mut(),
            OPEN_EXISTING,
            flags,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return None;
    }
    let data = query_reparse_ioctl(handle);
    // SAFETY: `handle` is valid and owned locally.
    unsafe { CloseHandle(handle) };
    data
}

#[allow(
    unsafe_code,
    reason = "DeviceIoControl populates the caller buffer up to MAX_REPARSE_BUFFER"
)]
fn query_reparse_ioctl(handle: HANDLE) -> Option<Vec<u8>> {
    let mut buffer = vec![0_u8; MAX_REPARSE_BUFFER];
    let mut returned: u32 = 0;
    let capacity = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
    // SAFETY: `handle` is open and `buffer` holds `capacity` writable bytes.
    let ok = unsafe {
        DeviceIoControl(
            handle,
            FSCTL_GET_REPARSE_POINT,
            null_mut(),
            0,
            buffer.as_mut_ptr().cast(),
            capacity,
            &raw mut returned,
            null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    let length = usize::try_from(returned).ok()?;
    buffer.truncate(length);
    Some(buffer)
}

#[cfg(test)]
mod tests;
