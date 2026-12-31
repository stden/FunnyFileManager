//! Purpose: unit tests for `S3Client` upload, copy and delete, alone and as one round trip.

use super::*;

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn test_s3_client_object_operations() -> io::Result<()> {
    let temp_dir = TempDir::new().expect("temp dir");
    let download_path = temp_dir.path().join("download.txt");
    let upload_path = temp_dir.path().join("upload.txt");
    fs::write(&upload_path, "payload")?;

    let get_response = ReplayEvent::new(
        Request::builder()
            .uri("https://s3.us-east-1.amazonaws.com/alpha/download.txt")
            .body(SdkBody::empty())
            .expect("request"),
        Response::builder()
            .status(200)
            .body(SdkBody::from("downloaded"))
            .expect("response"),
    );
    let client = build_test_client(vec![get_response, ok_event(), ok_event(), ok_event()]);

    client.download_object("alpha", "download.txt", &download_path)?;
    assert_eq!(fs::read_to_string(&download_path)?, "downloaded");

    client.upload_object("alpha", "upload.txt", &upload_path)?;
    client.copy_object("alpha", "upload.txt", "alpha", "copied.txt")?;
    client.delete_object("alpha", "copied.txt")?;

    Ok(())
}

#[test]
fn test_upload_object_error_response() {
    let temp_dir = TempDir::new().expect("temp dir");
    let upload_path = temp_dir.path().join("file.txt");
    fs::write(&upload_path, "data").unwrap();
    let client = build_test_client(vec![error_event(500)]);
    let result = client.upload_object("bucket", "key", &upload_path);
    assert!(result.is_err());
}

#[test]
fn test_upload_nonexistent_file() {
    let client = build_test_client(vec![ok_event()]);
    let bad_path = PathBuf::from("/nonexistent/path/file.txt");
    let result = client.upload_object("bucket", "key", &bad_path);
    assert!(result.is_err());
}

#[test]
fn test_delete_object_error_response() {
    let client = build_test_client(vec![error_event(500)]);
    let result = client.delete_object("bucket", "key");
    assert!(result.is_err());
}

#[test]
fn test_copy_object_error_response() {
    let client = build_test_client(vec![error_event(403)]);
    let result = client.copy_object("src-bucket", "src-key", "dst-bucket", "dst-key");
    assert!(result.is_err());
}

#[test]
fn test_copy_object_cross_bucket() -> io::Result<()> {
    // Verify copy works across different buckets
    let client = build_test_client(vec![ok_event()]);
    client.copy_object(
        "source-bucket",
        "path/to/file.txt",
        "dest-bucket",
        "new/location.txt",
    )?;
    Ok(())
}

#[test]
fn test_copy_object_rejects_invalid_source_before_network() {
    let client = build_test_client(vec![]);
    let invalid_cases = [
        ("", "key"),
        ("bucket", ""),
        ("bucket/../../other", "key"),
        ("bucket%2fother", "key"),
        ("bucket", "key%2e%2e"),
        ("bucket", "key?versionId=2"),
        ("bucket", "key#frag"),
        ("bucket", "key\ninjected"),
    ];
    for (src_bucket, src_key) in invalid_cases {
        let err = client
            .copy_object(src_bucket, src_key, "dest-bucket", "out.txt")
            .expect_err("invalid copy source must fail locally");
        assert_eq!(
            err.kind(),
            io::ErrorKind::InvalidInput,
            "{src_bucket}/{src_key}"
        );
    }
}

#[test]
fn test_upload_object_rejects_directory_and_symlink() -> io::Result<()> {
    let dir = TempDir::new()?;
    let client = build_test_client(vec![]);
    assert!(client.upload_object("bucket", "key", dir.path()).is_err());

    let target = dir.path().join("real.txt");
    fs::write(&target, "secret")?;
    let link = dir.path().join("alias.txt");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&target, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&target, &link).is_ok();
    if linked {
        assert!(client.upload_object("bucket", "key", &link).is_err());
    }
    Ok(())
}

#[test]
fn test_upload_object_rejects_file_exceeding_100_mib_before_network() -> io::Result<()> {
    let dir = TempDir::new()?;
    let sparse = dir.path().join("huge.bin");
    let file = fs::File::create(&sparse)?;
    file.set_len(100 * 1024 * 1024 + 1)?;
    drop(file);

    let client = build_test_client(vec![]);
    let err = client
        .upload_object("bucket", "huge.bin", &sparse)
        .expect_err("must reject >100 MiB");
    assert!(err.to_string().contains("100 MiB"), "{err}");
    Ok(())
}

#[test]
fn test_encode_copy_source_and_special_key_copy() -> io::Result<()> {
    assert_eq!(
        transfer::CopySource::parse("my-bucket", "a+b c привет/sub/f.txt")
            .expect("valid")
            .as_str(),
        "my-bucket/a%2Bb%20c%20%D0%BF%D1%80%D0%B8%D0%B2%D0%B5%D1%82/sub/f.txt"
    );
    let http_client = StaticReplayClient::new(vec![ok_event()]);
    let config = aws_sdk_s3::Config::builder()
        .credentials_provider(SharedCredentialsProvider::new(Credentials::for_tests()))
        .region(Region::new("us-east-1"))
        .http_client(http_client.clone())
        .behavior_version_latest()
        .build();
    let client = S3Client {
        client: Client::from_conf(config),
        runtime: tokio::runtime::Runtime::new().expect("runtime"),
        profile: "test".to_owned(),
        current_bucket: None,
        current_prefix: String::new(),
    };
    client.copy_object("alpha", "dir/a+b c привет.txt", "alpha", "out.txt")?;
    let requests = http_client.actual_requests().collect::<Vec<_>>();
    assert_eq!(
        requests[0].headers().get("x-amz-copy-source"),
        Some("alpha/dir/a%2Bb%20c%20%D0%BF%D1%80%D0%B8%D0%B2%D0%B5%D1%82.txt")
    );
    Ok(())
}
