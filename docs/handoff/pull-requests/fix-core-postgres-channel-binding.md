<!-- Purpose: Pull request description, English and Russian. -->

# Use the RFC 5929 certificate hash for PostgreSQL channel binding

## English

What was wrong: with a certificate signed with SHA-384 or SHA-512 the SCRAM channel binding did not match the server's.

How it is checked: `cargo test --lib postgres::tests::channel_binding::`; it fails before the fix.

What changed: the hash follows the certificate signature algorithm.

Not verified: a connection to a real PostgreSQL server; SHA-224 signatures get SHA-256.

## Русский

Что было не так: с сертификатом, подписанным с SHA-384 или SHA-512, привязка канала SCRAM не совпадала с серверной.

Как проверяется: `cargo test --lib postgres::tests::channel_binding::`; до исправления падает.

Что изменено: хеш выбирается по алгоритму подписи сертификата.

Что не проверено: соединение с настоящим сервером PostgreSQL; подписи с SHA-224 получают SHA-256.
