//! Snapshots keep session locks out of formatting.
use super::{Arc, Session};
pub(super) fn snapshot(session: &Session) -> Vec<String> {
    let handles =
        session.with_torrents(|items| items.map(|(_, h)| Arc::clone(h)).collect::<Vec<_>>());
    handles
        .iter()
        .map(|h| {
            let stats = h.stats();
            let name = h.name().unwrap_or_default();
            format!(
                "#{} {name} | {} | {} | {}",
                h.id(),
                stats.state,
                stats.progress_percent_human_readable(),
                stats.progress_bytes_human_readable()
            )
        })
        .collect()
}
