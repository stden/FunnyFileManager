//! Purpose: The raw Win32 calls behind the Windows platform wrappers: the
//! mounted-drive mask, a file's attribute bits, the environment broadcast,
//! registry string values, UAC elevation, named pipes, and live process/network
//! sampling and control. Filesystem wrappers also expose an exclusive rename.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::{GetLogicalDrives, MoveFileExW, SetFileAttributesW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

mod elevation;
mod event_log;
mod font;
mod network;
mod network_addrs;
mod pipe;
mod process_build;
mod process_control;
mod processes;
mod registry;
mod reparse;
mod system_info;
mod volumes;

#[cfg(not(test))]
pub use elevation::{edit_associated, open_associated};
pub use elevation::{is_elevated, launch_as_administrator, ElevatedProcess};
pub use event_log::query_events;
pub use event_log::query_system_events;
pub use font::ConsoleFont;
pub use network::{icmp_ping, read_network_adapters};
pub use network_addrs::read_net_endpoints;
pub use pipe::{accept, client_process_id, create_pipe, open_pipe, server_process_id};
pub use process_build::WinOwnerCache;
pub use process_control::{set_process_priority, terminate_process};
pub use processes::list_processes;
pub use registry::{read_registry_string, update_registry_string, RegistryHive};
pub use reparse::is_runnable_executable;
#[cfg(test)]
pub use system_info::now_filetime_ticks;
pub use system_info::{computer_name, cpu_load_percent, read_system_sample, sample_cpu_during};
pub use volumes::{decode_oem, system_directory, volume_id, volume_mount_point};

/// Run a Windows system tool by absolute path without opening a console.
pub fn run_system(program: &str, args: &[&str]) -> io::Result<std::process::Output> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    Command::new(system_directory()?.join(program))
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
}

/// The drive letters Windows has mounted, as `GetLogicalDrives`' bitmask:
/// bit 0 is `A:`, bit 25 is `Z:`. Zero means the call failed.
#[allow(
    unsafe_code,
    reason = "std has no call listing the mounted drive letters"
)]
#[must_use]
pub fn logical_drives() -> u32 {
    // SAFETY: `GetLogicalDrives` takes no arguments, reads no caller memory
    // and only returns a bitmask.
    unsafe { GetLogicalDrives() }
}

/// Replace `path`'s attribute bits (`FILE_ATTRIBUTE_HIDDEN`, `…_READONLY`, …).
#[allow(
    unsafe_code,
    reason = "std sets only the read-only bit; hidden, system and archive need Win32"
)]
pub fn set_file_attributes(path: &Path, attributes: u32) -> io::Result<()> {
    let wide = nul_terminated(path.as_os_str())?;
    // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the call,
    // and the function reads nothing else.
    if unsafe { SetFileAttributesW(wide.as_ptr(), attributes) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Move an entry on its own volume while leaving any existing destination intact.
#[allow(
    unsafe_code,
    reason = "std's Windows rename always requests replacement"
)]
pub fn rename_no_replace(source: &Path, destination: &Path) -> io::Result<()> {
    let source = nul_terminated(verbatim_entry(source)?.as_os_str())?;
    let destination = nul_terminated(verbatim_entry(destination)?.as_os_str())?;
    // SAFETY: Both NUL-terminated UTF-16 paths outlive the Win32 call. Zero
    // flags disallow replacing a destination or copying across volumes.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Canonicalizing the parent gives Win32 a long-path-capable verbatim path
/// without resolving the final entry or requiring the destination to exist.
fn verbatim_entry(path: &Path) -> io::Result<PathBuf> {
    let (parent, name) = path
        .parent()
        .zip(path.file_name())
        .ok_or(io::ErrorKind::InvalidInput)?;
    Ok(parent.canonicalize()?.join(name))
}

/// `text` as the NUL-terminated UTF-16 a Win32 call reads.
fn nul_terminated(text: &OsStr) -> io::Result<Vec<u16>> {
    let mut wide: Vec<u16> = text.encode_wide().collect();
    if wide.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a name contains a NUL character",
        ));
    }
    wide.push(0);
    Ok(wide)
}

/// How long one window may take to answer the broadcast.
const BROADCAST_TIMEOUT_MS: u32 = 1000;

/// Tell every top-level window that the environment changed, as `setx` and
/// the System Properties dialog do, so Explorer starts new programs with it.
pub fn broadcast_environment_change() -> io::Result<()> {
    broadcast_to(HWND_BROADCAST)
}

#[allow(
    unsafe_code,
    reason = "std cannot send a window message; WM_SETTINGCHANGE is how Windows announces a new environment"
)]
pub(super) fn broadcast_to(target: windows_sys::Win32::Foundation::HWND) -> io::Result<()> {
    let environment = nul_terminated(OsStr::new("Environment"))?;
    let section = environment.as_ptr().expose_provenance().cast_signed();
    let mut answer: usize = 0;
    // SAFETY: `section` points at `environment`, NUL-terminated UTF-16 that
    // outlives the call, which only reads it; `answer` is a valid place for
    // the result.
    let sent = unsafe {
        SendMessageTimeoutW(
            target,
            WM_SETTINGCHANGE,
            0,
            section,
            SMTO_ABORTIFHUNG,
            BROADCAST_TIMEOUT_MS,
            &raw mut answer,
        )
    };
    if sent == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
