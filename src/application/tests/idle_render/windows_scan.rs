//! A live read-only scan must paint its initial state and finish without another keystroke.

use super::*;
use crate::application::LoopState;
use crate::models::win_bottlenecks::{BottleneckId, BottleneckMode, BottleneckWork};
use crate::ops::win_bottlenecks;

#[test]
fn windows_scan_paints_progress_and_repaints_on_completion() -> io::Result<()> {
    let dir = TempDir::new()?;
    let mut app = app_at(dir.path())?;
    let mut state = LoopState::new(Arc::new(NoWsl));
    let screen = CountingBackend::new();
    let mut terminal = Terminal::new(screen.clone())?;
    win_bottlenecks::open(&mut app)?;
    state.prepare_frame(&mut terminal, &mut app)?;
    assert!(matches!(
        win_bottlenecks::current_state(&app),
        Some((BottleneckMode::Running(BottleneckWork::Scan), _))
    ));
    assert!(screen.text().contains("Scanning Windows"));
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        assert!(Instant::now() < deadline, "scan did not finish");
        thread::sleep(Duration::from_millis(10));
        state.prepare_frame(&mut terminal, &mut app)?;
        let Overlay::WinBottlenecks(dialog) = &app.overlay else {
            panic!("scanner closed before the results were displayed");
        };
        if dialog.mode == BottleneckMode::List {
            let ids: Vec<_> = dialog.findings.iter().map(|finding| finding.id).collect();
            assert_eq!(ids, BottleneckId::ALL);
            assert!(!screen.text().contains("Scanning Windows"));
            return Ok(());
        }
    }
}
