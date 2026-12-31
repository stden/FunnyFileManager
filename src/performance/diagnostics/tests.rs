//! Timing events are bounded and omit error payloads.
use super::*;
#[test]
fn distinguishes_work_from_drawing_and_bounds_history() {
    let mut stats = Performance::default();
    for _ in 0..50 {
        stats.observe("Operation failed");
    }
    stats.record("test", Duration::ZERO, Duration::from_millis(100));
    assert_eq!(stats.recent.len(), 40);
    let lines = stats.diagnostics().join("\n");
    assert!(lines.contains("40 errors retained"));
    assert!(lines.contains("frame rendering"));
}
