//! Purpose: A body of unknown length is not read past the download limit.

use super::*;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

const LIMIT: u64 = 64 * 1024;
const OFFERED: usize = 64 * 1024 * 1024;
/// What the two socket buffers may swallow after the client stopped reading.
const IN_FLIGHT: usize = 32 * 1024 * 1024;

/// Answers one request with a body whose end is only the end of the
/// connection, and returns how much of it the client let through.
fn serve_without_a_length() -> (String, JoinHandle<usize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listen");
    let endpoint = format!("http://{}", listener.local_addr().expect("address"));
    let sent = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("accept");
        let request = BufReader::new(socket.try_clone().expect("clone"));
        let headers = request.lines().map(|line| line.expect("header"));
        assert_ne!(headers.take_while(|line| !line.is_empty()).count(), 0);
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")
            .expect("reply");
        let chunk = [b'x'; 8 * 1024];
        let mut sent = 0;
        while sent < OFFERED && socket.write_all(&chunk).is_ok() {
            sent += chunk.len();
        }
        sent
    });
    (endpoint, sent)
}

fn client_of(endpoint: String) -> S3Client {
    let config = aws_sdk_s3::Config::builder()
        .credentials_provider(SharedCredentialsProvider::new(Credentials::for_tests()))
        .region(Region::new("us-east-1"))
        .endpoint_url(endpoint)
        .force_path_style(true)
        .behavior_version_latest()
        .build();
    S3Client {
        client: Client::from_conf(config),
        ..build_test_client(Vec::new())
    }
}

#[test]
fn download_of_unknown_length_stops_at_the_limit() {
    let dir = tempfile::TempDir::new().expect("temp dir");
    let destination = dir.path().join("endless.bin");
    let (endpoint, sent) = serve_without_a_length();
    let client = client_of(endpoint);

    let error = client
        .download_object_limited("bucket", "endless.bin", &destination, LIMIT)
        .expect_err("over the limit");
    let sent = sent.join().expect("server");

    assert!(error.to_string().contains("100 MiB"), "{error}");
    assert!(!destination.exists());
    assert!(
        sent < IN_FLIGHT,
        "{sent} of {OFFERED} bytes read with a limit of {LIMIT}"
    );
}
