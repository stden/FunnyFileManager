//! Smoke test for Windows `System` event log query wrapper.

use super::*;

#[test]
fn query_system_events_returns_at_most_limit_entries() -> io::Result<()> {
    let events = query_system_events(1)?;
    assert!(events.len() <= 1);
    Ok(())
}
