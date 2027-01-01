//! Purpose: Sessions opened on an MCP server are closed.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

use super::*;

const LAST: &str = "QUIT";

/// One request: its method and the session it named.
type Seen = (String, Option<String>);

/// Answers every request like a stateful server until [`LAST`] arrives.
fn stateful_server() -> (String, JoinHandle<Vec<Seen>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address").to_string();
    let seen = std::thread::spawn(move || {
        let mut seen = Vec::new();
        loop {
            let (mut socket, _) = listener.accept().expect("accept");
            let request = read_request(&socket);
            if request.0 == LAST {
                return seen;
            }
            seen.push(request);
            let body = r#"{"result":{"content":[]}}"#;
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: sid-1\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .expect("reply");
        }
    });
    (address, seen)
}

fn read_request(socket: &TcpStream) -> Seen {
    let mut reader = BufReader::new(socket);
    let mut line = String::new();
    reader.read_line(&mut line).expect("request line");
    let method = line.split_whitespace().next().expect("method").to_owned();
    let (mut session, mut length) = (None, 0);
    if method == LAST {
        return (method, None);
    }
    loop {
        line.clear();
        reader.read_line(&mut line).expect("header");
        let Some((name, value)) = line.trim_end().split_once(": ") else {
            break;
        };
        match name.to_ascii_lowercase().as_str() {
            "mcp-session-id" => session = Some(value.to_owned()),
            "content-length" => length = value.parse().expect("length"),
            _ => {}
        }
    }
    reader
        .read_exact(&mut vec![0; length])
        .expect("request body");
    (method, session)
}

#[test]
fn a_finished_call_closes_the_session_it_opened() {
    let (address, seen) = stateful_server();
    let server = HttpMcpServer {
        name: "svc".into(),
        url: format!("http://{address}/mcp"),
        ..HttpMcpServer::default()
    };
    let mut transport = HttpRpcTransport::with_test_url(&server, |_| None).expect("transport");

    call_tool_with(&mut transport, "svc", "tool", &json!({})).expect("call");
    let mut last = TcpStream::connect(address).expect("connect");
    writeln!(last, "{LAST}").expect("last request");

    let seen = seen.join().expect("server");
    assert_eq!(
        seen.last(),
        Some(&("DELETE".to_owned(), Some("sid-1".to_owned()))),
        "{seen:?}"
    );
}
