//! Tests for tools.

use super::*;
#[test]
fn bounded_queries_and_session_only_arguments() {
    for input in [
        "winevents system all 0",
        "winevents setup errors 501",
        "winevents invalid",
        "torrent pause -1",
        "torrent add",
    ] {
        assert!(matches!(Command::parse(input), Command::Invalid { .. }));
    }
    assert!(matches!(
        Command::parse("winevents Application errors 10"),
        Command::Tool(Tool::Events {
            channel: "Application",
            limit: 10,
            ..
        })
    ));
    assert_eq!(
        Command::parse("torrent add a b.torrent"),
        Command::Tool(Tool::Add("a b.torrent".into()))
    );
    assert!(crate::history::DurableLine::classify("torrent add magnet:?xt=private").is_none());
}
