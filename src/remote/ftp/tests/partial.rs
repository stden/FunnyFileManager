//! Purpose: A failed FTP upload leaves no partial file under a name it created itself.

use super::{connection, path, server};
use crate::models::RemotePath;
use crate::remote::WriteMode;
use std::io::{self, Read};

struct BrokenSource;

impl Read for BrokenSource {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::PermissionDenied.into())
    }
}

#[test]
fn interrupted_new_upload_is_removed_from_the_server() {
    let server = server::Server::start(false);
    let mut fs = connection(&server);
    let mut source = b"partial".as_slice().chain(BrokenSource);

    let uploaded = fs.upload(&path("/new.txt"), &mut source, WriteMode::CreateNew);
    let left: Vec<String> = fs
        .list(&RemotePath::root())
        .expect("list")
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    drop(fs);
    drop(server.finish());

    assert!(uploaded.is_err());
    assert_eq!(left, Vec::<String>::new());
}

#[test]
fn interrupted_overwrite_never_deletes_the_target() {
    let server = server::Server::start(false);
    let mut fs = connection(&server);
    let target = path("/old.txt");

    assert!(fs
        .upload(&target, &mut BrokenSource, WriteMode::Overwrite)
        .is_err());
    drop(fs);

    let commands = server.finish();
    assert!(!commands.iter().any(|command| command.starts_with("DELE")));
}
