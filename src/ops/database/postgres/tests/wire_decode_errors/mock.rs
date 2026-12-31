use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::models::database::{PgSslMode, PostgresEndpoint};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DecodeFail {
    ReadOnlyRefused,
    SchemasNull,
    TablesNullName,
    TablesNullKind,
    ColumnsNullName,
    ColumnsNullType,
    ColumnsNullNullable,
}

pub(super) fn spawn(mode: DecodeFail) -> PostgresEndpoint {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            drop(serve(stream, mode));
        }
    });
    PostgresEndpoint {
        host: "127.0.0.1".to_owned(),
        port,
        database: "postgres".to_owned(),
        user: "postgres".to_owned(),
        password_env: None,
        sslmode: PgSslMode::Disable,
        sslrootcert: None,
    }
}

fn serve(mut stream: TcpStream, mode: DecodeFail) -> io::Result<()> {
    handshake(&mut stream)?;
    let mut parses = 0_usize;
    loop {
        let mut tag = [0_u8; 1];
        if stream.read_exact(&mut tag).is_err() || tag[0] == b'X' {
            break;
        }
        let mut len_buf = [0_u8; 4];
        stream.read_exact(&mut len_buf)?;
        let len = usize::try_from(i32::from_be_bytes(len_buf) - 4).unwrap_or(0);
        let mut body = vec![0_u8; len];
        stream.read_exact(&mut body)?;
        dispatch(&mut stream, tag[0], &body, mode, &mut parses)?;
    }
    Ok(())
}

fn handshake(stream: &mut TcpStream) -> io::Result<()> {
    let mut hdr = [0_u8; 8];
    stream.read_exact(&mut hdr)?;
    let len = i32::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
    stream.read_exact(&mut vec![0_u8; usize::try_from(len - 8).unwrap_or(0)])?;
    frame(stream, b'R', &0_i32.to_be_bytes())?;
    frame(stream, b'S', b"client_encoding\0UTF8\0")?;
    frame(stream, b'K', &[0_u8; 8])?;
    frame(stream, b'Z', b"I")?;
    stream.flush()
}

fn dispatch(
    out: &mut TcpStream,
    tag: u8,
    body: &[u8],
    mode: DecodeFail,
    parses: &mut usize,
) -> io::Result<()> {
    match tag {
        b'Q' => handle_query(out, mode),
        b'P' => {
            *parses += 1;
            frame(out, b'1', &[])
        }
        b'D' => handle_describe(out, body.first().copied().unwrap_or(b'S'), mode, *parses),
        b'B' => frame(out, b'2', &[]),
        b'E' => handle_execute(out, mode, *parses),
        b'C' => frame(out, b'3', &[]),
        b'S' => {
            frame(out, b'Z', b"I")?;
            out.flush()
        }
        _ => Ok(()),
    }
}

fn handle_query(out: &mut TcpStream, mode: DecodeFail) -> io::Result<()> {
    if mode == DecodeFail::ReadOnlyRefused {
        frame(out, b'E', b"SERROR\0VERROR\0C42000\0Mrefused\0\0")?;
    } else {
        frame(out, b'C', b"SET\0")?;
    }
    frame(out, b'Z', b"I")?;
    out.flush()
}

fn handle_describe(
    out: &mut TcpStream,
    kind: u8,
    mode: DecodeFail,
    parses: usize,
) -> io::Result<()> {
    let (nparams, cols): (i16, &[&str]) = match mode {
        DecodeFail::SchemasNull => (0, &["nspname"]),
        DecodeFail::TablesNullName | DecodeFail::TablesNullKind => {
            (1, &["table_name", "table_type"])
        }
        DecodeFail::ColumnsNullName
        | DecodeFail::ColumnsNullType
        | DecodeFail::ColumnsNullNullable => {
            let names: &[&str] = if parses == 1 {
                &["attname"]
            } else {
                &["column_name", "data_type", "is_nullable"]
            };
            (2, names)
        }
        DecodeFail::ReadOnlyRefused => (0, &[]),
    };
    if kind == b'S' {
        let mut params = nparams.to_be_bytes().to_vec();
        for _ in 0..nparams {
            params.extend_from_slice(&25_u32.to_be_bytes());
        }
        frame(out, b't', &params)?;
    }
    write_text_cols(out, cols)
}

fn handle_execute(out: &mut TcpStream, mode: DecodeFail, parses: usize) -> io::Result<()> {
    let cells: &[Option<&[u8]>] = match mode {
        DecodeFail::SchemasNull => &[None],
        DecodeFail::TablesNullName => &[None, Some(b"BASE TABLE")],
        DecodeFail::TablesNullKind => &[Some(b"items"), None],
        DecodeFail::ColumnsNullName if parses > 1 => &[None, Some(b"text"), Some(b"YES")],
        DecodeFail::ColumnsNullType if parses > 1 => &[Some(b"id"), None, Some(b"YES")],
        DecodeFail::ColumnsNullNullable if parses > 1 => &[Some(b"id"), Some(b"text"), None],
        _ => return frame(out, b'C', b"SELECT 0\0"),
    };
    let mut row = i16::try_from(cells.len())
        .expect("cells")
        .to_be_bytes()
        .to_vec();
    for cell in cells {
        match cell {
            None => row.extend_from_slice(&(-1_i32).to_be_bytes()),
            Some(b) => {
                row.extend_from_slice(&i32::try_from(b.len()).expect("len").to_be_bytes());
                row.extend_from_slice(b);
            }
        }
    }
    frame(out, b'D', &row)?;
    frame(out, b'C', b"SELECT 1\0")
}

fn write_text_cols(out: &mut TcpStream, names: &[&str]) -> io::Result<()> {
    let mut payload = i16::try_from(names.len())
        .expect("cols")
        .to_be_bytes()
        .to_vec();
    for name in names {
        payload.extend_from_slice(name.as_bytes());
        payload.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 25]);
        payload.extend_from_slice(&(-1_i16).to_be_bytes());
        payload.extend_from_slice(&(-1_i32).to_be_bytes());
        payload.extend_from_slice(&0_i16.to_be_bytes());
    }
    frame(out, b'T', &payload)
}

fn frame(out: &mut TcpStream, tag: u8, payload: &[u8]) -> io::Result<()> {
    let len = i32::try_from(payload.len() + 4).expect("len");
    out.write_all(&[tag])?;
    out.write_all(&len.to_be_bytes())?;
    out.write_all(payload)
}
