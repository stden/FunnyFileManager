//! Error-path tests for streaming checksums and edge fingerprints.

use crate::checksum::{edge_fingerprint, finish_reader_hash, EDGE_THRESHOLD_BYTES};
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use tempfile::TempDir;

struct FailingReader;

impl io::Read for FailingReader {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("read boom"))
    }
}

#[test]
fn finish_reader_hash_propagates_read_errors() {
    let reader = io::BufReader::new(FailingReader);
    let err = finish_reader_hash(reader, Sha256::new()).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::Other);
}

#[test]
fn edge_fingerprint_returns_none_when_file_is_shorter_than_samples() {
    let dir = TempDir::new().expect("temp dir");
    let tiny = dir.path().join("tiny.bin");
    fs::write(&tiny, b"short").expect("write tiny");
    assert!(edge_fingerprint(&tiny, EDGE_THRESHOLD_BYTES).is_none());

    let half = dir.path().join("half.bin");
    fs::write(&half, vec![b'x'; 8 * 1024]).expect("write half");
    assert!(edge_fingerprint(&half, EDGE_THRESHOLD_BYTES).is_none());
}
