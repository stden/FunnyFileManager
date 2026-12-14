//! Purpose: Pin `databases.yaml` `sslmode` parsing and validation.

use super::*;

#[test]
fn postgres_sslmode_defaults_to_prefer_and_parses_all_variants() {
    let base = "- name: pg\n  kind: postgres\n  database: db\n  user: u\n";
    let default_spec = parse(base).expect("default sslmode");
    assert!(matches!(
        &default_spec[0].driver,
        Driver::Postgres(ep) if ep.sslmode == PgSslMode::Prefer
    ));
    for (raw, expected) in [
        ("disable", PgSslMode::Disable),
        ("prefer", PgSslMode::Prefer),
        ("require", PgSslMode::Require),
        ("verify-full", PgSslMode::VerifyFull),
        ("verify_full", PgSslMode::VerifyFull),
    ] {
        let yaml = format!("{base}  sslmode: {raw}\n");
        let parsed = parse(&yaml).expect(raw);
        assert!(
            matches!(&parsed[0].driver, Driver::Postgres(ep) if ep.sslmode == expected),
            "{raw}"
        );
    }
}

#[test]
fn invalid_sslmode_or_sqlite_sslmode_is_rejected() {
    let invalid =
        "- name: pg\n  kind: postgres\n  database: db\n  user: u\n  sslmode: allow-insecure\n";
    let err = parse(invalid).expect_err("unknown sslmode");
    assert!(matches!(err, LoadError::Malformed { .. }));
    assert!(!err.to_string().contains("allow-insecure"));

    let sqlite = "- name: s\n  kind: sqlite\n  path: /a.db\n  sslmode: require\n";
    assert_eq!(
        parse(sqlite).expect_err("sqlite sslmode"),
        LoadError::Invalid("sslmode only applies to postgres connections")
    );
}
