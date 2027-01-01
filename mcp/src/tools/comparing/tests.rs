use super::*;
use sha2::Digest;

#[test]
fn compare_file_pair_propagates_open_errors_and_hashes_multi_block_divergences() {
    let dir = tempfile::tempdir().unwrap();
    let left = dir.path().join("left.bin");
    let right = dir.path().join("right.bin");
    let missing = dir.path().join("absent.bin");

    let left_bytes = vec![b'a'; 64 * 1024];
    let mut right_bytes = left_bytes.clone();
    right_bytes[40_000] = b'z';
    fs::write(&left, &left_bytes).unwrap();
    fs::write(&right, &right_bytes).unwrap();

    assert!(compare_file_pair(&missing, &right).is_err());
    assert!(compare_file_pair(&left, &missing).is_err());

    let comparison = compare_file_pair(&left, &right).unwrap();
    let ComparisonOutcome::Different {
        offset,
        digests: Some(PairDigests {
            left_sha256,
            right_sha256,
        }),
    } = comparison.outcome
    else {
        panic!("expected equal-size divergence with both SHA-256 sums");
    };
    assert_eq!(offset, 40_000);
    assert_eq!(left_sha256, crate::checksum::checksum_file(&left).unwrap());
    assert_eq!(
        right_sha256,
        crate::checksum::checksum_file(&right).unwrap()
    );
}

#[test]
fn compare_file_pair_reports_single_side_eof_offset_without_hashing() {
    let dir = tempfile::tempdir().unwrap();
    let prefix = dir.path().join("prefix.bin");
    let longer = dir.path().join("longer.bin");
    fs::write(&prefix, b"abcdef").unwrap();
    fs::write(&longer, b"abcdef_extra").unwrap();

    let comparison = compare_file_pair(&prefix, &longer).unwrap();
    assert!(matches!(
        comparison.outcome,
        ComparisonOutcome::Different {
            offset: 6,
            digests: None
        }
    ));

    let mut hasher = sha2::Sha256::new();
    stream::update_shared_prefix(&mut hasher, b"ab", 10);
    assert_eq!(
        crate::checksum::hex_digest(hasher),
        crate::checksum::hex_digest(sha2::Sha256::new())
    );
}

#[test]
fn identical_streams_with_mismatched_size_hints_still_produce_content_hash() {
    let payload = b"concurrently grown content";
    let ComparisonOutcome::Identical(digest) = compare_streams(
        io::Cursor::new(payload),
        io::Cursor::new(payload),
        u64::try_from(payload.len()).unwrap(),
        0,
    )
    .unwrap() else {
        panic!("expected Identical");
    };
    let mut expected = sha2::Sha256::new();
    expected.update(payload);
    assert_eq!(digest, crate::checksum::hex_digest(expected));
}

struct FailAfter {
    prefix: &'static [u8],
    sent: bool,
}

impl io::Read for FailAfter {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.sent || self.prefix.is_empty() {
            return Err(io::Error::other("stream failed"));
        }
        let n = self.prefix.len().min(buf.len());
        buf[..n].copy_from_slice(&self.prefix[..n]);
        self.sent = true;
        Ok(n)
    }
}

#[test]
fn compare_streams_propagates_read_errors_on_either_side() {
    let fail = || FailAfter {
        prefix: b"",
        sent: false,
    };
    assert!(compare_streams(fail(), io::empty(), 0, 0).is_err());
    assert!(compare_streams(io::empty(), fail(), 0, 0).is_err());

    let left_fail = FailAfter {
        prefix: b"a",
        sent: false,
    };
    assert!(compare_streams(left_fail, io::Cursor::new(b"b"), 1, 1).is_err());

    let right_fail = FailAfter {
        prefix: b"b",
        sent: false,
    };
    assert!(compare_streams(io::Cursor::new(b"a"), right_fail, 1, 1).is_err());
}

#[test]
fn a_directory_listing_stopped_by_its_budget_says_so() {
    let root = tempfile::tempdir().unwrap();
    for name in ["a", "b"] {
        fs::write(root.path().join(name), "x").unwrap();
    }
    let (sizes, gaps) = directory_sizes(root.path(), 1);
    assert_eq!(sizes.len(), 1);
    assert!(gaps.truncated);
    let (_, whole) = directory_sizes(root.path(), 2);
    assert!(whole.complete());
}

#[test]
fn compare_file_pair_propagates_missing_and_directory_errors() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("a.txt");
    fs::write(&file, b"hi").unwrap();
    assert!(compare_file_pair(&root.path().join("missing"), &file).is_err());
    assert!(compare_file_pair(&file, &root.path().join("missing")).is_err());
    assert!(compare_file_pair(root.path(), &file).is_err());
}
