//! An S3 connection lists buckets from the configured endpoint.

use super::*;

#[cfg(not(feature = "s3"))]
#[test]
fn s3_connection_reports_unavailable_support() {
    let task = RemoteTask::ConnectS3 {
        profile: "fixture".into(),
    };
    assert!(matches!(
        jobs::execute(&task),
        Err(crate::remote::RemoteError::Unsupported(_))
    ));
}

#[cfg(feature = "s3")]
#[test]
fn s3_connection_lists_buckets_at_the_profile_endpoint() {
    const CHILD: &str = "FFM_TEST_S3_PROFILE_LIST";
    if std::env::var_os(CHILD).is_some() {
        assert_s3_listing();
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config");
    std::fs::write(&config, "[profile fixture]\nregion=us-east-1\n").unwrap();
    let creds = dir.path().join("credentials");
    std::fs::write(
        &creds,
        "[fixture]\naws_access_key_id=test\naws_secret_access_key=test\n",
    )
    .unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let worker = std::thread::spawn(move || serve_list(listener));
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .env(CHILD, "1")
        .env("AWS_CONFIG_FILE", config)
        .env("AWS_SHARED_CREDENTIALS_FILE", creds)
        .env("AWS_ENDPOINT_URL_S3", endpoint)
        .env("AWS_EC2_METADATA_DISABLED", "true")
        .env("AWS_MAX_ATTEMPTS", "1")
        .status()
        .unwrap();
    assert!(child.success());
    worker.join().unwrap();
}

#[cfg(feature = "s3")]
fn assert_s3_listing() {
    let task = RemoteTask::ConnectS3 {
        profile: "fixture".into(),
    };
    let outcome = jobs::execute(&task).expect("loopback list");
    assert!(
        matches!(outcome, RemoteOutcome::Listed { path, entries, .. } if path == RemotePath::root() && entries.iter().any(|e| e.name == "alpha"))
    );
}

#[cfg(feature = "s3")]
fn serve_list(listener: std::net::TcpListener) {
    use std::io::{BufRead, BufReader, Write};
    let (mut stream, _) = listener.accept().unwrap();
    let mut request = BufReader::new(&stream);
    let mut header = String::new();
    while request.read_line(&mut header).unwrap() > 0 && !header.ends_with("\r\n\r\n") {}
    assert!(header.starts_with("GET /"));
    let xml = "<ListAllMyBucketsResult><Buckets><Bucket><Name>alpha</Name></Bucket></Buckets></ListAllMyBucketsResult>";
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{xml}",
        xml.len()
    )
    .unwrap();
}
