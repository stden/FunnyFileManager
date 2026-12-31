//! Purpose: A failed upload leaves no partial file under a name it created itself.

use super::{FakeBackend, FakeFile, FAKE_SFTP_OPS};
use crate::models::RemotePath;
use crate::remote::sftp::SftpFs;
use crate::remote::{RemoteFs, WriteMode};
use std::io::{self, Read};

struct BrokenSource;

impl Read for BrokenSource {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::ConnectionReset.into())
    }
}

fn fake_fs() -> SftpFs<FakeBackend, FakeFile> {
    SftpFs {
        sftp: FakeBackend::default(),
        ops: &FAKE_SFTP_OPS,
    }
}

fn names(fs: &SftpFs<FakeBackend, FakeFile>) -> Vec<String> {
    let entries = fs.sftp.entries.lock().expect("lock");
    entries
        .keys()
        .map(|path| path.display().to_string())
        .collect()
}

#[test]
fn interrupted_new_upload_is_removed_from_the_server() {
    let mut fs = fake_fs();
    let path = RemotePath::parse("/work/new.txt").expect("path");
    let mut source = b"partial".as_slice().chain(BrokenSource);

    assert!(fs.upload(&path, &mut source, WriteMode::CreateNew).is_err());

    assert_eq!(names(&fs), Vec::<String>::new());
}

#[test]
fn new_upload_the_server_could_not_finish_is_removed_too() {
    let mut fs = fake_fs();
    let path = RemotePath::parse("/work/new.txt").expect("path");
    *fs.sftp.fail_close.lock().expect("lock") = true;

    assert!(fs
        .upload(&path, &mut b"whole".as_slice(), WriteMode::CreateNew)
        .is_err());

    assert_eq!(names(&fs), Vec::<String>::new());
}

#[test]
fn a_file_that_was_there_before_the_failed_upload_stays() {
    let mut fs = fake_fs();
    let path = RemotePath::parse("/work/old.txt").expect("path");
    fs.upload(&path, &mut b"old".as_slice(), WriteMode::CreateNew)
        .expect("first upload");

    for mode in [WriteMode::CreateNew, WriteMode::Overwrite] {
        assert!(fs.upload(&path, &mut BrokenSource, mode).is_err());
        assert_eq!(names(&fs), ["/work/old.txt"]);
    }
}
