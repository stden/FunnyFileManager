//! Unit tests for `decode_system_times` zero-status Win32 error fallback.

use super::*;

#[test]
fn decode_system_times_returns_error_when_win32_reports_zero() {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    assert!(decode_system_times(0, zero, zero, zero).is_err());
}

#[test]
fn sample_cpu_during_runs_local_reads_on_the_calling_worker() -> io::Result<()> {
    let start = std::time::Instant::now();
    let (worker, load) = sample_cpu_during(|| std::thread::current().id());
    assert_eq!(worker, std::thread::current().id());
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert!((0.0..=100.0).contains(&load?));
    Ok(())
}

#[test]
fn computer_name_and_cpu_load_percent_return_valid_values() -> io::Result<()> {
    let name = computer_name()?;
    assert_ne!(name.trim(), "");
    let pct = cpu_load_percent()?;
    assert!((0.0..=100.0).contains(&pct));
    Ok(())
}

#[test]
fn unchanged_counters_are_idle_and_a_short_name_buffer_reports_the_os_error() {
    assert_eq!(load_between((7, 10, 5), (7, 10, 5)), 0.0);
    assert_eq!(load_between((7, 10, 5), (9, 14, 9)), 75.0);
    assert!(read_computer_name(&mut [0]).is_err());
}
