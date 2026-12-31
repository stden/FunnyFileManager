//! Offline checks against deterministic HTML and invalid configurations.
use super::*;

#[test]
fn test_audit_limits_accept_boundaries_and_reject_overflow() {
    let rule = "{name: ok, level: error, metric: status, min: 200}";
    let config = |pages: usize, rules: usize, ms: u64| {
        let urls = vec!["https://example.org"; pages].join(",");
        let checks = vec![rule; rules].join(",");
        parse(&format!(
            "version: 1\ntimeout_ms: {ms}\npages: [{urls}]\nrules: [{checks}]"
        ))
    };
    assert!(config(1, 1, 100).is_ok());
    assert!(config(20, 128, 15000).is_ok());
    for (pages, rules, ms) in [
        (0, 1, 100),
        (21, 1, 100),
        (1, 0, 100),
        (1, 129, 100),
        (1, 1, 99),
        (1, 1, 15001),
    ] {
        assert!(config(pages, rules, ms).is_err());
    }
}

#[test]
fn test_seo_rule_validation_rejects_mismatched_metrics_and_attributes() {
    for fields in [
        "metric: bytes, pattern: x",
        "metric: header, min: 1",
        "metric: url, attr: title, min: 1",
        "select: img, pattern: x",
        "select: img, attr: src, pattern: '['",
        "select: title",
        "select: title, unknown: true, min: 1",
    ] {
        let yaml = format!("version: 1\npages: [https://example.org]\nrules:\n  - {{name: title, level: info, {fields}}}");
        assert!(parse(&yaml).is_err(), "{fields}");
    }
}

#[test]
fn test_report_checks_every_match_and_case_insensitive_headers() {
    let audit = parse(
        "version: 1
pages: [https://example.org]
rules:
  - {name: Mime, level: error, metric: header, attr: Content-Type, pattern: '^text/html'}
  - {name: Images, level: warning, select: img, attr: alt, min: 1, hint: Describe}
  - {name: Missing, level: info, select: h1, attr: text, min: 1}",
    )
    .unwrap();
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("content-type", "text/html".parse().unwrap());
    let page = Page {
        html: Html::parse_document("<img alt='a'><img alt=' '><img>"),
        status: 200,
        elapsed_ms: 10,
        bytes: 42,
        headers,
        url: url("https://example.org").unwrap(),
    };
    let text = report(&audit.rules, &page).unwrap().join("\n");
    assert!(text.contains("PASS  Mime"));
    assert!(text.contains("WARN  Images | 2 invalid of 3 matches | Describe"));
    assert!(text.contains("INFO  Missing | 0 invalid of 0 matches"));
}

#[test]
fn rejects_ambiguous_or_unbounded_settings() {
    for rule in [
        "{name: test, level: info, select: h1, min: 2, max: 1}",
        "{name: test, level: error, select: '[', min: 1}",
        "{name: test, level: error, select: h1, metric: url, min: 1}",
    ] {
        assert!(parse(&format!(
            "version: 1\npages: [https://example.org]\nrules: [{rule}]"
        ))
        .is_err());
    }
    assert!(url("file:///tmp").is_err());
    assert!(url("https://user:pass@example.org").is_err());
}

#[test]
fn example_checks_document_and_transport() {
    let config = parse(include_str!("../../../../../site.seo")).unwrap();
    let page = Page {
        html: Html::parse_document(
            "<html lang='en'><title>Page title</title><h1>Title</h1><img src='x'>",
        ),
        status: 200,
        elapsed_ms: 20,
        bytes: 80,
        headers: reqwest::header::HeaderMap::new(),
        url: url("https://example.org").unwrap(),
    };
    let lines = report(&config.rules, &page).unwrap().join("\n");
    assert!(lines.contains("PASS  HTTP status"));
    assert!(lines.contains("PASS  One H1"));
    assert!(lines.contains("ERROR  Missing alt"));
    assert_eq!(report(&config.rules, &page).unwrap().join("\n"), lines);

    let unprepared: Rule =
        serde_norway::from_str("{name: r, level: error, select: h1, min: 1}").unwrap();
    assert!(unprepared.check(&page).is_err());
}

fn spawn_test_server() -> (u16, u16, std::thread::JoinHandle<()>) {
    use std::io::{Read as _, Write as _};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let dead_port = {
        let tmp = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        tmp.local_addr().unwrap().port()
    };
    let handle = std::thread::spawn(move || {
        let big = vec![b'x'; 2 * 1024 * 1024 + 8];
        let responses: [&[u8]; 3] = [b"<html><title>Hi</title></html>", &big, b"\xff\xfe"];
        for body in responses {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                drop(stream.read(&mut buf));
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                drop(stream.write_all(head.as_bytes()));
                drop(stream.write_all(body));
            }
        }
    });
    (port, dead_port, handle)
}

#[test]
fn run_fetches_loopback_pages_handles_errors_and_honors_budget() {
    let (port, dead_port, handle) = spawn_test_server();
    let temp = tempfile::tempdir().unwrap();
    let cfg = temp.path().join("site.seo");
    let yaml = format!(
        "version: 1\npages:\n  - http://127.0.0.1:{port}/ok\n  - http://127.0.0.1:{port}/big\n  - http://127.0.0.1:{port}/utf8\n  - http://127.0.0.1:{dead_port}/dead\nrules:\n  - {{name: title, level: error, select: title, min: 1}}\n"
    );
    std::fs::write(&cfg, yaml).unwrap();
    let out = run(&cfg).unwrap().join("\n");
    handle.join().unwrap();
    assert!(out.contains("PASS  title"));
    assert!(out.contains("ERROR  Page exceeds 2 MiB"));
    assert!(out.contains("ERROR  "));

    let timed_out = run_with_budget(&cfg, Duration::ZERO).unwrap().join("\n");
    assert!(timed_out.contains("Time limit reached"));
}
