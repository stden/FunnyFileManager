//! Purpose: Pin the rows the PostgreSQL driver reads from a test server: pages of
//! 200 with a shorter last page, every type shown as text, a NULL shown as NULL,
//! control characters shown as dots, and a table that is missing refused. Runs
//! only when `FFM_TEST_POSTGRES_URL` names a test server.

use super::super::rows;
use crate::models::database::PageEnd;
use crate::ops::database::fixtures::table_ref;
use crate::ops::database::test_server::{server, Scratch};
use crate::ops::database::DbError;

#[test]
fn rows_come_in_pages_of_200_with_a_shorter_last_page() {
    let Some(server) = server() else { return };
    let mut scratch = Scratch::create(&server, "paging");
    scratch.run(
        "CREATE TABLE @schema.big (n integer);
         INSERT INTO @schema.big SELECT generate_series(1, 450);",
    );
    let mut client = server.connect();
    let big = table_ref(&scratch.schema, "big");

    let first = rows(&mut client, &big, 0).expect("first page");
    assert_eq!(first.rows.len(), 200);
    assert_eq!(first.end, PageEnd::More);
    assert_eq!(first.rows[0][0], "1");
    assert_eq!(first.columns, vec!["n".to_owned()]);

    let second = rows(&mut client, &big, 200).expect("second page");
    assert_eq!(second.rows.len(), 200);
    assert_eq!(second.end, PageEnd::More);
    assert_eq!(second.rows[0][0], "201");

    let last = rows(&mut client, &big, 400).expect("last page");
    assert_eq!(last.rows.len(), 50);
    assert_eq!(last.end, PageEnd::Last);
    assert_eq!(last.rows[49][0], "450");
}

/// A table of several types: a row of values and a row of NULLs.
const KINDS_SQL: &str =
    "CREATE TABLE @schema.kinds (id integer, flag boolean, at timestamp, data bytea, note text);
     INSERT INTO @schema.kinds VALUES
       (1, true, '2024-01-02 03:04:05', '\\xdeadbeef', E'tab\\there\\nbreak'),
       (2, NULL, NULL, NULL, NULL);";

const VALUES_ROW: [&str; 5] = [
    "1",
    "true",
    "2024-01-02 03:04:05",
    "\\xdeadbeef",
    "tab·here·break",
];

#[test]
fn every_type_is_shown_as_text_and_a_null_as_null() {
    let Some(server) = server() else { return };
    let mut scratch = Scratch::create(&server, "values");
    scratch.run(KINDS_SQL);
    let kinds = table_ref(&scratch.schema, "kinds");
    let page = rows(&mut server.connect(), &kinds, 0).expect("rows");
    assert_eq!(
        page.columns,
        ["id", "flag", "at", "data", "note"].map(str::to_owned)
    );
    assert_eq!(
        page.rows,
        vec![
            VALUES_ROW.map(str::to_owned),
            ["2", "NULL", "NULL", "NULL", "NULL"].map(str::to_owned),
        ]
    );
    assert_eq!(page.end, PageEnd::Last);
}

#[test]
fn an_empty_table_and_an_odd_name_still_give_their_column_names() {
    let Some(server) = server() else { return };
    let mut scratch = Scratch::create(&server, "empty_rows");
    scratch.run("CREATE TABLE @schema.\"odd\"\"name.v 1\" (\"a \"\"b\"\"\" text);");
    let page = rows(
        &mut server.connect(),
        &table_ref(&scratch.schema, "odd\"name.v 1"),
        0,
    )
    .expect("rows");
    assert_eq!(page.columns, vec!["a \"b\"".to_owned()]);
    assert_eq!(page.rows, Vec::<Vec<String>>::new());
    assert_eq!(page.end, PageEnd::Last);
}

#[test]
fn a_table_that_is_missing_is_a_driver_error() {
    let Some(server) = server() else { return };
    let scratch = Scratch::create(&server, "missing");
    let Err(DbError::Driver(text)) = rows(
        &mut server.connect(),
        &table_ref(&scratch.schema, "absent"),
        0,
    ) else {
        panic!("a driver error")
    };
    assert!(text.starts_with("db error"), "{text}");
}

#[test]
fn empty_column_table_returns_empty_page_without_invalid_select() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            drop(serve_zero_column(&mut stream));
        }
    });
    let endpoint = crate::models::database::PostgresEndpoint {
        host: "127.0.0.1".to_owned(),
        port,
        database: "postgres".to_owned(),
        user: "postgres".to_owned(),
        password_env: None,
        sslmode: crate::models::database::PgSslMode::Disable,
        sslrootcert: None,
    };
    let mut client = super::super::connect(&endpoint, None).expect("connect");
    let page = rows(&mut client, &table_ref("public", "zero"), 0).expect("zero-col page");
    assert_eq!(page.columns, Vec::<String>::new());
    assert_eq!(page.rows, Vec::<Vec<String>>::new());
    assert_eq!(page.end, PageEnd::Last);
}

fn serve_zero_column(stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    use std::io::Read as _;
    let mut len_buf = [0_u8; 4];
    stream.read_exact(&mut len_buf)?;
    let startup_len = usize::try_from(i32::from_be_bytes(len_buf) - 4).unwrap_or(0);
    stream.read_exact(&mut vec![0_u8; startup_len])?;
    pg_frame(stream, b'R', &0_i32.to_be_bytes())?;
    pg_frame(stream, b'K', &[0_u8; 8])?;
    pg_frame(stream, b'Z', b"I")?;
    while let Ok(tag) = {
        let mut t = [0_u8; 1];
        stream.read_exact(&mut t).map(|()| t)
    } {
        if tag[0] == b'X' {
            break;
        }
        stream.read_exact(&mut len_buf)?;
        let n = usize::try_from(i32::from_be_bytes(len_buf) - 4).unwrap_or(0);
        let mut body = vec![0_u8; n];
        stream.read_exact(&mut body)?;
        reply_zero_column(stream, tag[0], &body)?;
    }
    Ok(())
}

fn reply_zero_column(
    stream: &mut std::net::TcpStream,
    tag: u8,
    body: &[u8],
) -> std::io::Result<()> {
    match tag {
        b'Q' if body.starts_with(b"SET SESSION") => {
            pg_frame(stream, b'C', b"SET\0")?;
            pg_frame(stream, b'Z', b"I")
        }
        b'Q' => pg_frame(stream, b'E', b"SERROR\0MSELECT  FROM invalid\0\0"),
        b'P' => pg_frame(stream, b'1', &[]),
        b'D' => {
            pg_frame(stream, b't', &0_i16.to_be_bytes())?;
            pg_frame(stream, b'T', &0_i16.to_be_bytes())
        }
        b'S' => pg_frame(stream, b'Z', b"I"),
        _ => Ok(()),
    }
}

fn pg_frame(stream: &mut std::net::TcpStream, tag: u8, payload: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let len = i32::try_from(payload.len() + 4).unwrap_or(4);
    stream.write_all(&[tag])?;
    stream.write_all(&len.to_be_bytes())?;
    stream.write_all(payload)?;
    stream.flush()
}
