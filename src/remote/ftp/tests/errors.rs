//! Purpose: Cover CRLF argument guards, handshake/login failures, and FTP I/O error paths.

use super::super::{copy_buffered_write, finish_login, passive_socket};
use super::{connection, path, server};
use crate::models::{HostName, Port, Protocol, RemotePath, Session};
use crate::remote::{connect_with, Credentials, UnixMode, WriteMode};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener};

#[test]
fn crlf_paths_are_rejected_at_every_ftp_operation() {
    let server = server::Server::start(false);
    let mut fs = connection(&server);
    let bad = RemotePath::root().join("bad\r\nX").expect("path");
    let ok = path("/ok.txt");
    let mode = UnixMode::parse("0644").expect("mode");

    assert!(fs.list(&bad).is_err());
    assert!(fs.download(&bad, &mut Vec::new()).is_err());
    assert!(fs
        .upload(&bad, &mut b"a".as_slice(), WriteMode::Overwrite)
        .is_err());
    assert!(fs.mkdir(&bad).is_err());
    assert!(fs.remove_file(&bad).is_err());
    assert!(fs.rmdir(&bad).is_err());
    assert!(fs.rename(&bad, &ok).is_err());
    assert!(fs.rename(&ok, &bad).is_err());
    assert!(fs.chmod(&bad, mode).is_err());
    assert!(fs.replace_file(&bad, &ok).is_err());
    assert!(fs.replace_file(&ok, &bad).is_err());
    drop(fs);
    drop(server.finish());
}

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("read failed"))
    }
}

#[test]
fn buffered_upload_and_closed_passive_socket_report_errors() {
    let mut sink = Vec::new();
    assert!(copy_buffered_write(&mut FailingReader, &mut sink).is_err());

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    drop(listener);
    assert!(passive_socket(IpAddr::V4(Ipv4Addr::LOCALHOST), port).is_err());
}

fn spawn_custom_ftp(
    handler: impl FnOnce(std::net::TcpStream) + Send + 'static,
) -> (Session, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let handle = std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            handler(stream);
        }
    });
    let session = Session::new(
        Protocol::Ftp,
        HostName::new("127.0.0.1").expect("host"),
        Port::new(port).expect("port"),
        None,
    );
    (session, handle)
}

#[test]
fn connect_and_type_errors_abort_login_cleanly() {
    let (closed_session, h1) = spawn_custom_ftp(drop);
    assert!(connect_with(&closed_session, &Credentials::default()).is_err());
    drop(h1.join());

    let (bad_type_session, h2) = spawn_custom_ftp(|mut stream| {
        drop(writeln!(stream, "220 ready\r"));
        let mut reader = BufReader::new(stream.try_clone().expect("clone"));
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            let cmd = line.trim_end();
            if cmd.starts_with("USER") {
                drop(writeln!(stream, "331 pass\r"));
            } else if cmd.starts_with("PASS") {
                drop(writeln!(stream, "230 ok\r"));
            } else if cmd.starts_with("TYPE") {
                drop(writeln!(stream, "500 no binary\r"));
                break;
            }
            line.clear();
        }
    });
    assert!(connect_with(&bad_type_session, &Credentials::default()).is_err());
    drop(h2.join());
}

fn serve_failing_transfers(mut stream: std::net::TcpStream) {
    drop(writeln!(stream, "220 ready\r"));
    let mut reader = BufReader::new(stream.try_clone().expect("clone"));
    let mut passive: Option<TcpListener> = None;
    let mut line = String::new();
    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        let cmd = line.trim_end().to_owned();
        line.clear();
        match cmd.split(' ').next().unwrap_or("") {
            "USER" => drop(writeln!(stream, "331 pass\r")),
            "PASS" => drop(writeln!(stream, "230 ok\r")),
            "TYPE" => drop(writeln!(stream, "200 ok\r")),
            "PASV" | "EPSV" => reply_passive(&mut stream, &cmd, &mut passive),
            "MLSD" => drop(writeln!(stream, "502 no mlsd\r")),
            "STOR" if cmd.ends_with("/bad_finish") => {
                finish_stor_with_err(&mut stream, &mut passive);
            }
            "LIST" | "RETR" | "STOR" => drop(writeln!(stream, "550 denied\r")),
            _ => drop(writeln!(stream, "502 unsupported\r")),
        }
    }
}

fn reply_passive(stream: &mut std::net::TcpStream, cmd: &str, passive: &mut Option<TcpListener>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    *passive = Some(listener);
    if cmd.starts_with("EPSV") {
        drop(writeln!(stream, "229 (|||{port}|)\r"));
    } else {
        drop(writeln!(
            stream,
            "227 (127,0,0,1,{},{})\r",
            port / 256,
            port % 256
        ));
    }
}

fn finish_stor_with_err(stream: &mut std::net::TcpStream, passive: &mut Option<TcpListener>) {
    drop(writeln!(stream, "150 data\r"));
    if let Some(listener) = passive.take() {
        if let Ok((mut data, _)) = listener.accept() {
            drop(io::copy(&mut data, &mut io::sink()));
        }
    }
    drop(writeln!(stream, "552 disk full\r"));
}

#[test]
fn fallback_list_retr_stor_and_finish_errors_propagate() {
    let (session, handle) = spawn_custom_ftp(serve_failing_transfers);
    let socket = crate::remote::connection::socket(&session).expect("socket");
    let peer = socket.peer_addr().expect("peer").ip();
    let client = suppaftp::FtpStream::connect_with_stream(socket).expect("ftp");
    let mut fs = finish_login(client, peer, "anonymous", "").expect("login");

    assert!(fs.list(&RemotePath::root()).is_err());
    assert!(fs.download(&path("/a"), &mut Vec::new()).is_err());
    assert!(fs
        .upload(&path("/a"), &mut b"hi".as_slice(), WriteMode::Overwrite)
        .is_err());
    assert!(fs
        .upload(
            &path("/bad_finish"),
            &mut b"hi".as_slice(),
            WriteMode::Overwrite
        )
        .is_err());
    drop(fs);
    drop(handle.join());
}
