//! Smoke test for Windows `System` event log query wrapper.

use super::*;

#[test]
fn query_system_events_returns_at_most_limit_entries() -> io::Result<()> {
    let events = query_system_events(1)?;
    assert!(events.len() <= 1);
    Ok(())
}

#[test]
fn distinguishes_exhausted_queries_from_invalid_handles_and_channels() -> io::Result<()> {
    let absent = query_events("System", "*[System[(EventID=1 and EventID=2)]]", 1)?;
    assert!(absent.is_empty());
    assert!(query_events("FunnyFileManager-Nonexistent-Test-Channel", "*", 1).is_err());
    assert!(read_event_batch(0, 1).is_err());
    drop(EventHandle(0));
    Ok(())
}

#[test]
fn invalid_events_and_missing_publishers_have_no_rendered_message() {
    assert!(render_xml(0).is_err());
    assert_eq!(format_message(0, "name\0with-nul"), "");
    assert_eq!(
        format_message(0, "FunnyFileManager-Nonexistent-Publisher"),
        ""
    );
    assert_eq!(read_formatted_message(0, 0), "");
}

#[test]
fn a_failed_second_read_propagates_the_error_for_both_buffer_units() {
    for units_per_word in [1, 2] {
        let mut calls = 0;
        let result = read_wide_output(units_per_word, |capacity, buffer, size| {
            calls += 1;
            if capacity == 0 {
                assert!(buffer.is_null());
                *size = 6;
            } else {
                assert_eq!(capacity, 6);
                assert!(!buffer.is_null());
            }
            false
        });
        assert!(result.is_err());
        assert_eq!(calls, 2);
    }
}

#[test]
fn zero_limit_returns_empty_and_collect_batches_skips_corrupt_entries() -> io::Result<()> {
    assert!(query_system_events(0)?.is_empty());
    assert!(read_event_batch(0, 0)?.is_empty());
    assert!(collect_batches(0, |_| Ok::<Vec<u32>, io::Error>(vec![1]), |_| None)?.is_empty());
    let mut call = 0;
    let items = collect_batches(
        3,
        |_| {
            call += 1;
            Ok::<Vec<u32>, io::Error>(if call == 1 { vec![1, 2] } else { vec![3, 4, 5] })
        },
        |id| {
            (*id != 2).then(|| RawEvent {
                xml: id.to_string(),
                message: String::new(),
            })
        },
    )?;
    let ids: Vec<&str> = items.iter().map(|e| e.xml.as_str()).collect();
    assert_eq!(ids, ["1", "3", "4"]);
    Ok(())
}
