<!-- Purpose: Pull request description, English and Russian. -->

# Keep one bad known_hosts line from blocking every SFTP host

## English

What was wrong: one unparsable `known_hosts` line refused connections to every host, and `@revoked` had no effect.

How it is checked: `cargo test --lib known_hosts_lines`; the tests fail before the fix.

What changed: line by line reading that refuses a damaged record of the checked host and a revoked key.

Not verified: a connection to a real SSH server.

## Русский

Что было не так: одна неразбираемая строка в `known_hosts` запрещала соединение со всеми узлами, а `@revoked` не действовал.

Как проверяется: `cargo test --lib known_hosts_lines`; до исправления падают.

Что изменено: построчное чтение с отказом при повреждённой записи проверяемого узла и при отозванном ключе.

Что не проверено: соединение с настоящим сервером SSH.
