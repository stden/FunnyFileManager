<!-- Purpose: Pull request description, English and Russian. -->

# Add sslrootcert for PostgreSQL verify-full with a private CA

## English

What was added: the `sslrootcert` key for `sslmode: verify-full` with a private certificate authority.

How it is checked: `cargo test --lib a_private_ca_is_named_by_sslrootcert` and `cargo test --lib ops::database`.

What changed: the configuration, the TLS setup, one line in the README.

Not verified: a connection to a real PostgreSQL server.

## Русский

Что добавлено: ключ `sslrootcert` для `sslmode: verify-full` с частным центром сертификации.

Как проверяется: `cargo test --lib a_private_ca_is_named_by_sslrootcert` и `cargo test --lib ops::database`.

Что изменено: конфигурация, установка TLS, строка в README.

Что не проверено: соединение с настоящим сервером PostgreSQL.
