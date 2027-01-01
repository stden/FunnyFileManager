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
}

#[test]
fn parses_torrent_controls_and_security_event_queries() {
    assert_eq!(
        Command::parse("torrent resume 2"),
        Command::Tool(Tool::Resume(2))
    );
    assert!(matches!(
        Command::parse("torrent foo 1"),
        Command::Invalid { .. }
    ));
    assert!(matches!(
        Command::parse("winevents Security all 5"),
        Command::Tool(Tool::Events {
            channel: "Security",
            limit: 5,
            ..
        })
    ));
    assert!(matches!(
        Command::parse("winevents system bogus 5"),
        Command::Invalid { .. }
    ));
    assert!(crate::history::DurableLine::classify("torrent add magnet:?xt=private").is_none());
}

#[test]
fn every_tool_variant_reports_a_static_label() {
    let cases = [
        (Tool::Models, "LLMs"),
        (Tool::Chats, "AI sessions"),
        (Tool::Debug, "Diagnostics"),
        (
            Tool::Events {
                channel: "System",
                filter: "*",
                limit: 10,
            },
            "Event log",
        ),
        (Tool::Audit("site.seo".into()), "SEO audit"),
        (Tool::Markdown("a.md".into()), "Markdown"),
        (Tool::Pdf("a.md".into()), "PDF"),
        (Tool::Torrents, "Torrents"),
        (Tool::Add("a.torrent".into()), "Torrent add"),
        (Tool::Pause(1), "Torrent pause"),
        (Tool::Resume(1), "Torrent resume"),
    ];
    for (tool, expected) in cases {
        assert_eq!(tool.label(), expected);
    }
}

#[test]
fn web_services_accept_only_their_verb_and_keep_arguments_out_of_history() {
    for (verb, label) in [
        ("gsc", "Google Search Console"),
        ("search-console", "Google Search Console"),
        ("linear", "Linear"),
    ] {
        let Command::Tool(tool) = Command::parse(&format!("  {verb}  ")) else {
            panic!("expected built-in command {verb}");
        };
        assert_eq!(tool.label(), label);
        assert!(super::super::VERBS.contains(&verb));
        let extra = format!("{verb} https://example.invalid/");
        assert!(matches!(Command::parse(&extra), Command::Invalid { .. }));
        assert!(crate::history::DurableLine::classify(&extra).is_none());
    }
}
