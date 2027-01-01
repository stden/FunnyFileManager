//! Purpose: Tests for native Windows diagnostic reports: the viewer they open,
//! performance metrics formatting, Event Log XML formatting, and non-Windows status.

use super::event_xml::format_event_line;
use super::perf_report::format_performance_report;
use super::report::{open_report_viewer, report_lines};
use super::*;
use crate::scroll::ScrollTop;

#[test]
fn test_open_report_with_populates_viewer() {
    let mut app = App::new().expect("test setup");

    open_report_with(&mut app, SYSTEM_MESSAGES_TITLE, || {
        Ok("first line\nsecond line".to_owned())
    })
    .expect("the report runner cannot fail");

    let viewer = app.get_viewer().expect("viewer should open");
    assert_eq!(viewer.title(), SYSTEM_MESSAGES_TITLE);
    assert_eq!(viewer.lines, vec!["first line", "second line"]);
    assert_eq!(app.status_text(), format!("Opened {SYSTEM_MESSAGES_TITLE}"));
}

#[test]
fn test_open_report_with_uses_placeholder_for_empty_output() {
    let mut app = App::new().expect("test setup");

    open_report_with(&mut app, PERFORMANCE_TITLE, || Ok(" \n\n".to_owned()))
        .expect("the report runner cannot fail");

    let viewer = app.get_viewer().expect("viewer should open");
    assert_eq!(viewer.title(), PERFORMANCE_TITLE);
    assert_eq!(viewer.lines, vec!["<no data>"]);
}

#[test]
fn test_open_windows_system_messages_on_current_platform() {
    let mut app = App::new().expect("test setup");
    open_windows_system_messages(&mut app).expect("system messages report");

    #[cfg(not(windows))]
    assert!(app.status_text().contains("only available on Windows"));

    #[cfg(windows)]
    assert!(app.is_overlay_active() || app.status_text().contains("error"));
}

#[test]
fn test_open_windows_performance_checker_on_current_platform() {
    let mut app = App::new().expect("test setup");
    open_windows_performance_checker(&mut app).expect("performance report");

    #[cfg(not(windows))]
    assert!(app.status_text().contains("only available on Windows"));

    #[cfg(windows)]
    assert!(app.is_overlay_active() || app.status_text().contains("error"));
}

#[test]
fn test_open_report_with_error_propagates() {
    let mut app = App::new().expect("test setup");
    let result = open_report_with(&mut app, "Test", || Err(io::Error::other("test error")));
    assert!(result.is_err());
    assert!(!app.is_overlay_active());
}

#[test]
fn test_report_lines_filters_trims_and_uses_placeholder() {
    assert_eq!(
        report_lines("first\n\n  \nsecond\n"),
        vec!["first", "second"]
    );
    assert_eq!(report_lines("  padded  "), vec!["padded"]);
    assert_eq!(report_lines(""), vec!["<no data>"]);
    assert_eq!(report_lines("   \n  \n  "), vec!["<no data>"]);
}

#[test]
fn test_open_report_viewer_sets_scroll_title_and_status() {
    let mut app = App::new().expect("test setup");
    open_report_viewer(&mut app, "My Report", "line1\nline2");
    let viewer = app.get_viewer().expect("viewer");
    assert_eq!(viewer.scroll, ScrollTop::TOP);
    assert_eq!(viewer.title(), "My Report");
    assert_eq!(app.status_text(), "Opened My Report");
}

#[test]
fn test_format_performance_report_keeps_labels_and_fixed_disks() {
    let gib = 1024 * 1024 * 1024_u64;
    let mib = 1024 * 1024_u64;
    let text = format_performance_report(
        "host",
        12.5,
        8192 * mib,
        2048 * mib,
        &[('C', 25 * gib, 100 * gib), ('D', 0, 0)],
    );
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        vec![
            "Computer: host",
            "CPU Load: 12.5%",
            "Memory Free: 2048.0 MB / 8192.0 MB",
            "C: Used: 75.0% Free: 25.0 GB / 100.0 GB",
            "D: Used: 0.0% Free: 0.0 GB / 0.0 GB",
        ]
    );
}

#[test]
fn test_format_event_line_extracts_fields_and_flattens_message() {
    let xml = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event"><System><Provider Name="Provider"/><EventID>42</EventID><Level>2</Level><TimeCreated SystemTime="2026-11-04T12:34:56.1234567Z"/></System></Event>"#;
    assert_eq!(
        format_event_line(xml, " first\r\nsecond \n").unwrap(),
        "2026-11-04 12:34:56Z [Error] Provider (42) first second"
    );
    assert_eq!(
        format_event_line(xml, "").unwrap(),
        "2026-11-04 12:34:56Z [Error] Provider (42)"
    );
    for (number, name) in [
        (1, "Critical"),
        (3, "Warning"),
        (4, "Information"),
        (5, "Verbose"),
        (0, "Unknown"),
    ] {
        let xml = xml.replace("<Level>2", &format!("<Level>{number}"));
        assert!(format_event_line(&xml, "")
            .unwrap()
            .contains(&format!("[{name}]")));
    }
}

#[test]
fn test_format_event_line_rejects_missing_attributes_and_malformed_xml() {
    let xml = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event"><System><Provider Name="Provider"/><EventID>42</EventID><Level>2</Level><TimeCreated SystemTime="2026-11-04T12:34:56.1234567Z"/></System></Event>"#;
    for (attribute, message) in [
        ("Name=", "missing Provider Name"),
        ("SystemTime=", "missing TimeCreated SystemTime"),
    ] {
        assert_eq!(
            format_event_line(&xml.replace(attribute, "Unused="), "")
                .unwrap_err()
                .to_string(),
            message
        );
    }
    assert!(format_event_line("<bad", "").is_err());
}

#[test]
fn test_format_event_line_rejects_missing_system_and_bad_timestamp() {
    assert_eq!(
        format_event_line("<Event/>", "").unwrap_err().to_string(),
        "missing System node"
    );
    let bad_ts = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event"><System><Provider Name="P"/><TimeCreated SystemTime="not-a-date"/></System></Event>"#;
    assert!(format_event_line(bad_ts, "").is_err());
}
