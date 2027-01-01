//! Purpose: asking about one path must not enumerate its whole folder.

use super::{connection, path, server};
use crate::models::EntryKind;
use crate::remote::{RemoteError, WriteMode};

fn listings(commands: &[String]) -> usize {
    commands
        .iter()
        .filter(|command| command.starts_with("MLSD") || command.starts_with("LIST"))
        .count()
}

#[test]
fn uploading_new_files_does_not_list_the_destination_folder() {
    let server = server::Server::start(false);
    let mut fs = connection(&server);
    for name in ["/a", "/b", "/c"] {
        fs.upload(&path(name), &mut b"x".as_slice(), WriteMode::CreateNew)
            .expect("upload");
    }
    assert_eq!(
        fs.upload(&path("/a"), &mut b"y".as_slice(), WriteMode::CreateNew),
        Err(RemoteError::AlreadyExists(path("/a")))
    );
    let facts = fs.stat(&path("/b")).expect("stat");
    assert_eq!((facts.kind, facts.size.bytes()), (EntryKind::File, 1));
    assert_eq!(facts.mode.map(crate::remote::UnixMode::bits), Some(0o644));
    assert_eq!(
        fs.stat(&path("/absent")),
        Err(RemoteError::NotFound(path("/absent")))
    );
    drop(fs);
    assert_eq!(listings(&server.finish()), 0);
}

/// `MLST` may describe a link's target; only a listing names the link itself,
/// so anything but a plain file is still looked up there.
#[test]
fn a_folder_is_still_confirmed_by_the_parent_listing() {
    let server = server::Server::start(false);
    let mut fs = connection(&server);
    assert_eq!(
        fs.stat(&path("/folder")),
        Err(RemoteError::NotFound(path("/folder")))
    );
    drop(fs);
    assert_eq!(listings(&server.finish()), 1);
}

#[test]
fn a_server_without_mlst_is_asked_for_the_listing() {
    let server = server::Server::start(true);
    let mut fs = connection(&server);
    fs.upload(&path("/a"), &mut b"abc".as_slice(), WriteMode::Overwrite)
        .expect("upload");
    assert_eq!(fs.stat(&path("/a")).expect("stat").size.bytes(), 3);
    drop(fs);
    let commands = server.finish();
    assert!(commands.iter().any(|command| command == "MLST /a"));
    assert!(commands.iter().any(|command| command.starts_with("LIST")));
}

#[test]
fn the_root_has_no_metadata_and_a_refusal_is_reported() {
    let server = server::Server::start(false);
    let mut fs = connection(&server);
    assert_eq!(
        fs.stat(&crate::models::RemotePath::root()),
        Err(RemoteError::Unsupported("stat root"))
    );
    assert_eq!(
        fs.stat(&path("/locked")),
        Err(RemoteError::Failed("FTP server refused the operation"))
    );
    assert_eq!(
        fs.upload(&path("/locked"), &mut b"x".as_slice(), WriteMode::CreateNew),
        Err(RemoteError::Failed("FTP server refused the operation"))
    );
    drop(fs);
    assert_eq!(listings(&server.finish()), 0);
}
