//! Purpose: Mock Postgres wire responses covering read-only startup and NULL column decoding errors.

mod mock;

use super::super::{columns, connect, schemas, tables};
use crate::ops::database::fixtures::{name, table_ref};
use crate::ops::database::DbError;
use mock::{spawn, DecodeFail};

#[test]
fn connect_and_catalog_queries_surface_wire_and_null_decode_errors() {
    assert!(matches!(
        connect(&spawn(DecodeFail::ReadOnlyRefused), None),
        Err(DbError::Driver(_))
    ));
    let mut c1 = connect(&spawn(DecodeFail::SchemasNull), None).expect("connect");
    assert!(matches!(schemas(&mut c1), Err(DbError::Driver(_))));

    for mode in [DecodeFail::TablesNullName, DecodeFail::TablesNullKind] {
        let mut client = connect(&spawn(mode), None).expect("connect");
        assert!(matches!(
            tables(&mut client, &name("public")),
            Err(DbError::Driver(_))
        ));
    }

    let tbl = table_ref("public", "items");
    for mode in [
        DecodeFail::ColumnsNullName,
        DecodeFail::ColumnsNullType,
        DecodeFail::ColumnsNullNullable,
    ] {
        let mut client = connect(&spawn(mode), None).expect("connect");
        assert!(matches!(
            columns(&mut client, &tbl),
            Err(DbError::Driver(_))
        ));
    }
}
