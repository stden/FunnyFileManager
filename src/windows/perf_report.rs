//! Native Windows performance summary formatting and collection (`:winperf`).

#[cfg(windows)]
use std::io;

#[cfg(windows)]
use crate::diskfree::DriveKind;
#[cfg(all(windows, not(test)))]
use crate::diskfree::{capacity, drive_kind};
#[cfg(all(windows, not(test)))]
use crate::platform::logical_drives;
#[cfg(windows)]
use crate::platform::{computer_name, cpu_load_percent, read_system_sample};
#[cfg(all(windows, test))]
use tests::{capacity, drive_kind, logical_drives};

/// Formats the Windows performance report text using MiB/GiB units.
#[must_use]
pub(super) fn format_performance_report(
    host: &str,
    cpu_load_pct: f64,
    mem_total_bytes: u64,
    mem_avail_bytes: u64,
    fixed_disks: &[(char, u64, u64)],
) -> String {
    let mut lines = vec![
        format!("Computer: {host}"),
        format!("CPU Load: {cpu_load_pct:.1}%"),
        format!(
            "Memory Free: {} MB / {} MB",
            tenths_shifted(mem_avail_bytes, 20),
            tenths_shifted(mem_total_bytes, 20),
        ),
    ];
    for &(letter, free, total) in fixed_disks {
        let used = total.saturating_sub(free);
        lines.push(format!(
            "{letter}: Used: {}% Free: {} GB / {} GB",
            tenths_percent(used, total),
            tenths_shifted(free, 30),
            tenths_shifted(total, 30),
        ));
    }
    lines.join("\n")
}

fn tenths_shifted(bytes: u64, shift: u32) -> String {
    let half = 1_u128 << shift.saturating_sub(1);
    let tenths = (u128::from(bytes).saturating_mul(10).saturating_add(half)) >> shift;
    format!("{}.{}", tenths / 10, tenths % 10)
}

fn tenths_percent(numerator: u64, denominator: u64) -> String {
    if denominator == 0 {
        return "0.0".to_owned();
    }
    let scaled = u128::from(numerator).saturating_mul(1000);
    let half = u128::from(denominator) / 2;
    let tenths = (scaled.saturating_add(half) / u128::from(denominator)).min(1000);
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Collects host name, CPU load, memory availability, and fixed-disk usage natively.
#[cfg(windows)]
pub(super) fn collect_performance_report() -> io::Result<String> {
    let host = computer_name()?;
    let cpu = cpu_load_percent()?;
    let sample = read_system_sample()?;
    let (mem_total, mem_avail) = sample
        .memory
        .map_or((0, 0), |mem| (mem.total.bytes(), mem.available.bytes()));
    let mask = logical_drives();
    let mut disks = Vec::new();
    for bit in 0_u8..26 {
        if (mask & (1_u32 << bit)) == 0 {
            continue;
        }
        let letter = char::from(b'A' + bit);
        let root = std::path::PathBuf::from(format!("{letter}:\\"));
        if drive_kind(&root) == DriveKind::Fixed {
            if let Some(cap) = capacity(&root) {
                disks.push((letter, cap.available, cap.total));
            }
        }
    }
    Ok(format_performance_report(
        &host, cpu, mem_total, mem_avail, &disks,
    ))
}

#[cfg(all(test, windows))]
mod tests;
