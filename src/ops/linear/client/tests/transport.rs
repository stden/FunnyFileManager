//! Exercise the HTTP transport against a one-shot loopback server without credentials.
use super::{page, Reply, Request};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

#[test]
fn rejected_client_configuration_does_not_expose_header_contents() {
    let builder = reqwest::blocking::Client::builder().user_agent("private\r\nmalformed");
    let error = super::super::http::client(builder).unwrap_err();
    assert_eq!(error, "Could not start Linear client");
}

#[test]
fn transport_accepts_a_graphql_response_and_hides_connect_errors() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}/", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut bytes = [0; 1024];
        assert!(socket.read(&mut bytes).unwrap() > 0);
        let body = page(false, None).to_string();
        write!(
            socket,
            "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    let request = Request::List(None);
    let send = || super::super::send(&request, client.post(&endpoint));
    assert!(matches!(send(), Ok(Reply::List { next: None, .. })));
    server.join().unwrap();
    assert_eq!(send().unwrap_err(), "Could not reach Linear");
}
