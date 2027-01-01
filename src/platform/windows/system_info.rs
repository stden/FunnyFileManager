//! Purpose: Reads Windows system-wide CPU counters, RAM/pagefile sizes, and
//! uptime through `GetSystemTimes`, `GlobalMemoryStatusEx` and `GetTickCount64`.

use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::time::Duration;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::SystemInformation::{
    GetSystemTimeAsFileTime, GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::System::WindowsProgramming::GetComputerNameW;

use crate::models::{CoreSample, CpuCounters, MemorySample, SwapSample, SystemSample};
use crate::platform::windows_parse::{filetime_ticks, memory_and_swap, ticks_to_duration};

/// Current UTC wall-clock stamp in 100-ns `FILETIME` ticks, used to compute
/// how long each running process has been alive (`TIME+` / `Elapsed`).
#[allow(
    unsafe_code,
    reason = "GetSystemTimeAsFileTime matches GetProcessTimes units"
)]
#[must_use]
pub fn now_filetime_ticks() -> u64 {
    let mut now = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    // SAFETY: `now` is a valid writable `FILETIME` on the stack.
    unsafe { GetSystemTimeAsFileTime(&raw mut now) };
    filetime_ticks(now.dwLowDateTime, now.dwHighDateTime)
}

/// Reads system-wide CPU counters, logical core count, memory, swap and uptime.
pub fn read_system_sample() -> io::Result<SystemSample> {
    let (idle, kernel, user) = raw_system_times()?;
    // On Windows `lpKernelTime` includes `lpIdleTime`.
    let system_ticks = kernel.saturating_sub(idle);
    let total = CpuCounters {
        user: ticks_to_duration(user),
        nice: Duration::ZERO,
        system: ticks_to_duration(system_ticks),
        idle: ticks_to_duration(idle),
        virtualised: Duration::ZERO,
    };
    let cores = split_across_cores(idle, system_ticks, user);
    let (memory, swap) = read_memory().map_or((None, None), |(m, s)| (Some(m), Some(s)));
    Ok(SystemSample {
        total,
        cores,
        memory,
        swap,
        load: None,
        uptime: Some(Duration::from_millis(uptime_millis())),
        running: None,
    })
}

#[allow(unsafe_code, reason = "std exposes no system-wide CPU counter API")]
fn raw_system_times() -> io::Result<(u64, u64, u64)> {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    // SAFETY: all three pointers address valid writable `FILETIME` locals.
    let ok = unsafe { GetSystemTimes(&raw mut idle, &raw mut kernel, &raw mut user) };
    decode_system_times(ok, idle, kernel, user)
}

fn decode_system_times(
    ok: i32,
    idle: FILETIME,
    kernel: FILETIME,
    user: FILETIME,
) -> io::Result<(u64, u64, u64)> {
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((
        filetime_ticks(idle.dwLowDateTime, idle.dwHighDateTime),
        filetime_ticks(kernel.dwLowDateTime, kernel.dwHighDateTime),
        filetime_ticks(user.dwLowDateTime, user.dwHighDateTime),
    ))
}

fn split_across_cores(idle: u64, system: u64, user: u64) -> Vec<CoreSample> {
    let count = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let n = u64::try_from(count).unwrap_or(1).max(1);
    let per_core = CpuCounters {
        user: ticks_to_duration(user / n),
        nice: Duration::ZERO,
        system: ticks_to_duration(system / n),
        idle: ticks_to_duration(idle / n),
        virtualised: Duration::ZERO,
    };
    let limit = u16::try_from(count).unwrap_or(u16::MAX);
    (0..limit)
        .map(|index| CoreSample {
            index,
            counters: per_core,
        })
        .collect()
}

#[allow(unsafe_code, reason = "std exposes no physical RAM or pagefile query")]
fn read_memory() -> Option<(MemorySample, SwapSample)> {
    let mut status = MEMORYSTATUSEX {
        dwLength: u32::try_from(size_of::<MEMORYSTATUSEX>()).unwrap_or(0),
        ..MEMORYSTATUSEX::default()
    };
    // SAFETY: `status` is initialized with `dwLength = sizeof(MEMORYSTATUSEX)`.
    let ok = unsafe { GlobalMemoryStatusEx(&raw mut status) };
    (ok != 0).then(|| {
        memory_and_swap(
            status.ullTotalPhys,
            status.ullAvailPhys,
            status.ullTotalPageFile,
            status.ullAvailPageFile,
        )
    })
}

#[allow(unsafe_code, reason = "std exposes no monotonic boot uptime")]
fn uptime_millis() -> u64 {
    // SAFETY: `GetTickCount64` takes no arguments and reads no memory.
    unsafe { GetTickCount64() }
}

/// Samples overall CPU load percentage across a short interval via `GetSystemTimes`.
pub fn cpu_load_percent() -> io::Result<f64> {
    sample_cpu_during(|| ()).1
}

/// Run other probes between counter reads, waiting only for the remainder of
/// the sample interval. Failed CPU counters do not suppress independent probes.
pub fn sample_cpu_during<T>(read: impl FnOnce() -> T) -> (T, io::Result<f64>) {
    let first = raw_system_times();
    let start = std::time::Instant::now();
    let report = read();
    let load = first.and_then(|before| {
        std::thread::sleep(Duration::from_millis(200).saturating_sub(start.elapsed()));
        raw_system_times().map(|after| load_between(before, after))
    });
    (report, load)
}

fn load_between(first: (u64, u64, u64), second: (u64, u64, u64)) -> f64 {
    let idle = second.0.saturating_sub(first.0);
    let kernel = second.1.saturating_sub(first.1);
    let user = second.2.saturating_sub(first.2);
    let total = kernel.saturating_add(user);
    if total == 0 {
        return 0.0;
    }
    let busy = total.saturating_sub(idle);
    let pct = f64::from(u32::try_from((busy.saturating_mul(1000)) / total).unwrap_or(1000)) / 10.0;
    pct.clamp(0.0, 100.0)
}

/// Reads the local `NetBIOS` computer name via `GetComputerNameW`.
pub fn computer_name() -> io::Result<String> {
    read_computer_name(&mut [0_u16; 256])
}

#[allow(
    unsafe_code,
    reason = "GetComputerNameW reads the Windows machine name"
)]
fn read_computer_name(buffer: &mut [u16]) -> io::Result<String> {
    let mut len = u32::try_from(buffer.len()).map_err(io::Error::other)?;
    // SAFETY: `buffer` holds `len` writable UTF-16 code units.
    let ok = unsafe { GetComputerNameW(buffer.as_mut_ptr(), &raw mut len) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let used = usize::try_from(len).unwrap_or(0).min(buffer.len());
    Ok(OsString::from_wide(buffer.get(..used).unwrap_or(&[]))
        .to_string_lossy()
        .into_owned())
}

#[cfg(test)]
mod tests;
