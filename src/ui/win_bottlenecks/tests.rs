//! Purpose: Rendering tests for the Windows Performance Bottlenecks dialog.

use ratatui::Terminal;

use crate::models::win_bottlenecks::{
    BottleneckField, BottleneckFinding, BottleneckId, BottleneckMode, BottleneckSeverity, Elevation,
};
use crate::models::{App, Confirm, Overlay};
use crate::ops::win_bottlenecks::open_with;
use crate::test_support::{buffer_text, WritableTestBackend};

fn draw(app: &mut App) -> Terminal<WritableTestBackend> {
    let mut terminal = Terminal::new(WritableTestBackend::new(110, 32)).unwrap();
    terminal.draw(|frame| crate::ui::ui(frame, app)).unwrap();
    terminal
}

fn findings() -> Vec<BottleneckFinding> {
    vec![
        BottleneckFinding {
            id: BottleneckId::PowerThrottling,
            severity: BottleneckSeverity::Warning,
            detail: "Balanced plan may throttle bursts".to_owned(),
            checked: false,
        },
        BottleneckFinding {
            id: BottleneckId::NtfsLastAccess,
            severity: BottleneckSeverity::Critical,
            detail: "Last-access writes enabled".to_owned(),
            checked: false,
        },
    ]
}

#[test]
fn list_screen_renders_summary_privilege_findings_and_buttons() {
    let mut app = App::new().expect("app");
    open_with(&mut app, findings(), Elevation::Standard);
    let terminal = draw(&mut app);
    let text = buffer_text(&terminal);
    for expected in [
        "Windows Performance Bottlenecks",
        "2 bottleneck(s) found (1 critical, 1 warning)",
        "Session: Standard user — [Admin] fixes need elevation",
        "[x] [WARNING] Power plan and CPU throttling — Balanced plan may throttle bursts",
        "[ ] [CRITICAL] NTFS last-access disk overhead [Admin] — Last-access writes enabled",
        "Select all issues",
        "Fix selected",
        "Rescan",
        "Close",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
}

#[test]
fn confirm_screen_renders_checked_items_and_admin_note() {
    let mut app = App::new().expect("app");
    open_with(&mut app, findings(), Elevation::Standard);
    if let Overlay::WinBottlenecks(dialog) = &mut app.overlay {
        dialog.field = BottleneckField::FixSelected;
        dialog.findings[1].checked = true;
        dialog.mode = BottleneckMode::Confirm {
            answer: Confirm::No,
        };
    }
    let terminal = draw(&mut app);
    let text = buffer_text(&terminal);
    for expected in [
        "Fix Windows Bottlenecks",
        "Apply automated fixes for the selected bottlenecks?",
        "Power plan and CPU throttling",
        "Note: [Admin] fixes require Administrator rights.",
        "Yes",
        "No",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
}

#[test]
fn elevated_sessions_skip_the_admin_warning() {
    let mut app = App::new().unwrap();
    open_with(&mut app, findings(), Elevation::Administrator);
    assert!(buffer_text(&draw(&mut app)).contains("Session: Administrator"));
    crate::ops::win_bottlenecks::select_issues(&mut app);
    crate::ops::win_bottlenecks::request_fix(&mut app);
    let text = buffer_text(&draw(&mut app));
    assert!(text.contains("Fix Windows Bottlenecks"));
    assert!(!text.contains("require Administrator rights"));
}

#[test]
fn only_read_only_scans_offer_close_while_busy() {
    use super::BottleneckWork;
    let mut app = App::new().unwrap();
    open_with(&mut app, findings(), Elevation::Standard);
    for work in [
        BottleneckWork::Scan,
        BottleneckWork::Rescan,
        BottleneckWork::Apply,
    ] {
        if let Overlay::WinBottlenecks(dialog) = &mut app.overlay {
            dialog.mode = BottleneckMode::Running(work);
        }
        let text = buffer_text(&draw(&mut app));
        assert!(text.contains(work.label()), "{text}");
        assert_eq!(text.contains("Close"), work != BottleneckWork::Apply);
        assert!(!text.contains("Fix selected"));
    }
}
