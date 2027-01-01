//! Purpose: Safe sample construction, SID cache, pre-flight control checks and
//! Win32 error mapping shared by `processes` and `process_control`.

use std::collections::HashMap;
use std::io;
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_PARAMETER,
};

use crate::models::{
    ControlError, ControlRefusal, MemoryUsage, Owner, Pid, Priority, PriorityChange, ProcessKey,
    ProcessKind, ProcessSample, ProcessState, Signal, Start, StartTime,
};
use crate::platform::windows_parse::{settable_from_nice, wide_buf_to_string, win32_from_settable};

/// Reused SID-to-username cache across samples in one `TaskList` session.
#[derive(Default)]
pub struct WinOwnerCache {
    pub(super) by_sid: HashMap<Vec<u8>, String>,
}

pub(super) struct HandleDetails {
    pub(super) start: Start,
    pub(super) cpu_time: Duration,
    pub(super) running_for: Option<Duration>,
    pub(super) image_path: Option<String>,
    pub(super) memory: Option<MemoryUsage>,
    pub(super) priority: Priority,
    pub(super) owner: Owner,
}

impl Default for HandleDetails {
    fn default() -> Self {
        Self {
            start: Start::Unknown,
            cpu_time: Duration::ZERO,
            running_for: None,
            image_path: None,
            memory: None,
            priority: Priority::Unknown,
            owner: Owner::Unknown,
        }
    }
}

pub(super) fn build_sample(
    raw_pid: u32,
    raw_parent: u32,
    threads: u32,
    exe_buf: &[u16],
    details: HandleDetails,
) -> Option<ProcessSample> {
    let pid = Pid::new(raw_pid)?;
    let name = wide_buf_to_string(exe_buf);
    let kind = if pid.get() == 4 {
        ProcessKind::KernelThread
    } else {
        ProcessKind::User
    };
    Some(ProcessSample {
        key: ProcessKey::new(pid, details.start),
        parent: Pid::new(raw_parent),
        command: details.image_path.unwrap_or_else(|| name.clone()),
        name,
        owner: details.owner,
        state: ProcessState::Running,
        priority: details.priority,
        threads: threads.max(1),
        cpu_time: details.cpu_time,
        memory: details.memory,
        running_for: details.running_for,
        kind,
    })
}

pub(super) fn validate_terminate(
    key: ProcessKey,
    signal: Signal,
    own: Pid,
) -> Result<(Pid, StartTime), ControlError> {
    if !matches!(signal, Signal::Terminate | Signal::Kill) {
        return Err(ControlError::Unsupported);
    }
    if key.pid() == own {
        return Err(ControlError::Refused(ControlRefusal::OwnProcess));
    }
    if key.pid().get() == 4 {
        return Err(ControlError::Refused(ControlRefusal::KernelThread));
    }
    let Start::Known(expected) = key.start() else {
        return Err(ControlError::Unverifiable);
    };
    Ok((key.pid(), expected))
}

pub(super) fn validate_priority(
    key: ProcessKey,
    change: PriorityChange,
) -> Result<(Pid, StartTime, u32), ControlError> {
    if key.pid().get() == 4 {
        return Err(ControlError::Refused(ControlRefusal::KernelThread));
    }
    let Start::Known(expected) = key.start() else {
        return Err(ControlError::Unverifiable);
    };
    let settable = match change {
        PriorityChange::Class(c) => c,
        PriorityChange::Nice(nice) => settable_from_nice(nice),
    };
    Ok((key.pid(), expected, win32_from_settable(settable)))
}

pub(super) fn map_win32_error(err: &io::Error) -> ControlError {
    match err.raw_os_error().and_then(|c| u32::try_from(c).ok()) {
        Some(ERROR_INVALID_PARAMETER) => ControlError::Gone,
        Some(ERROR_ACCESS_DENIED) => ControlError::PermissionDenied,
        _ if err.kind() == io::ErrorKind::PermissionDenied => ControlError::PermissionDenied,
        _ => ControlError::Failed(err.kind()),
    }
}

pub(super) fn lookup_sid_with(
    mut call: impl FnMut(&mut Vec<u16>, &mut u32, &mut Vec<u16>, &mut u32) -> (bool, u32),
) -> Option<String> {
    let (mut name, mut domain) = (vec![0_u16; 128], vec![0_u16; 128]);
    let (mut name_len, mut dom_len) = (128_u32, 128_u32);
    let (ok, err) = call(&mut name, &mut name_len, &mut domain, &mut dom_len);
    let final_ok = if ok {
        true
    } else if err == ERROR_INSUFFICIENT_BUFFER
        && (1..=4096).contains(&name_len)
        && (1..=4096).contains(&dom_len)
    {
        name.resize(usize::try_from(name_len).ok()?, 0);
        domain.resize(usize::try_from(dom_len).ok()?, 0);
        call(&mut name, &mut name_len, &mut domain, &mut dom_len).0
    } else {
        false
    };
    let n = usize::try_from(name_len).ok()?;
    (final_ok && n > 0).then(|| String::from_utf16_lossy(name.get(..n).unwrap_or(&[])))
}

pub(super) fn read_growing_utf16(
    initial: usize,
    max: usize,
    mut fill: impl FnMut(&mut [u16], &mut u32) -> (bool, u32),
) -> Option<String> {
    let mut cap = initial.min(max);
    loop {
        let mut buf = vec![0_u16; cap];
        let mut len = u32::try_from(buf.len()).unwrap_or(0);
        let (ok, err) = fill(&mut buf, &mut len);
        if ok {
            let written = usize::try_from(len).ok()?;
            return (written > 0)
                .then(|| String::from_utf16_lossy(buf.get(..written).unwrap_or(&[])));
        }
        if err != ERROR_INSUFFICIENT_BUFFER || cap >= max {
            return None;
        }
        cap = cap.saturating_mul(2).min(max);
    }
}

pub(super) fn resolve_owner_sid(
    sid_bytes: Option<Vec<u8>>,
    cache: &mut HashMap<Vec<u8>, String>,
    lookup: fn(&[u8]) -> Option<String>,
) -> Owner {
    let Some(sid_bytes) = sid_bytes else {
        return Owner::Unknown;
    };
    if let Some(cached) = cache.get(&sid_bytes) {
        return Owner::Named(cached.clone());
    }
    lookup(&sid_bytes).map_or(Owner::Unknown, |name| {
        cache.insert(sid_bytes, name.clone());
        Owner::Named(name)
    })
}

#[cfg(test)]
mod tests;
