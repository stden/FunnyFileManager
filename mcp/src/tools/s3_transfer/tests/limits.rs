//! Purpose: Download bounds and replacement, without any connection.

use super::*;

/// A body of `chunks` kibibytes that counts how many were taken from it.
struct Counted<'a> {
    chunks: usize,
    taken: &'a mut usize,
}

impl Chunks for Counted<'_> {
    async fn next_chunk(&mut self) -> Option<Result<bytes::Bytes, String>> {
        tokio::task::yield_now().await;
        (*self.taken < self.chunks).then(|| {
            *self.taken += 1;
            Ok(bytes::Bytes::from(vec![b'x'; 1024]))
        })
    }
}

#[tokio::test]
async fn an_oversized_body_is_abandoned_as_soon_as_it_passes_the_limit() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("download");
    let mut taken = 0;
    let body = Counted {
        chunks: 100,
        taken: &mut taken,
    };
    assert!(save_download(body, &path, false, 4096).await.is_err());
    assert_eq!(taken, 5, "the whole body was read before the size check");
    assert!(!path.exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn an_existing_file_is_replaced_only_on_request() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("download");
    fs::write(&path, b"original").unwrap();
    let mut taken = 0;
    let body = Counted {
        chunks: 1,
        taken: &mut taken,
    };
    assert!(save_download(body, &path, false, 4096).await.is_err());
    assert_eq!(fs::read(&path).unwrap(), b"original");
    taken = 0;
    let body = Counted {
        chunks: 1,
        taken: &mut taken,
    };
    assert_eq!(save_download(body, &path, true, 4096).await.unwrap(), 1024);
    assert_eq!(fs::read(&path).unwrap().len(), 1024);
}
