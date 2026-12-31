//! Purpose: Verify `ServerMetrics` atomic counters and `InFlightGuard` RAII cleanup.

use super::*;

#[test]
fn in_flight_guard_increments_and_decrements_across_outcomes() {
    let metrics = ServerMetrics::default();
    assert_eq!(metrics.snapshot().in_flight, 0);

    {
        let _guard = metrics.enter_call();
        assert_eq!(metrics.snapshot().in_flight, 1);
        let _nested = metrics.enter_call();
        assert_eq!(metrics.snapshot().in_flight, 2);
    }

    let snap = metrics.snapshot();
    assert_eq!(snap.in_flight, 0);

    assert!(CallOutcome::Ok.is_ok());
    assert!(!CallOutcome::Error.is_ok());
    metrics.record_outcome(CallOutcome::Ok);
    metrics.record_outcome(CallOutcome::Error);
    metrics.record_rate_limited();
    metrics.record_rejected_connection();

    let updated = metrics.snapshot();
    assert_eq!(updated.tool_calls_total, 2);
    assert_eq!(updated.tool_errors_total, 1);
    assert_eq!(updated.rate_limited_total, 1);
    assert_eq!(updated.rejected_connections, 1);
}
