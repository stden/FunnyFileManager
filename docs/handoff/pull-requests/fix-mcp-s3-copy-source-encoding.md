<!-- Purpose: Pull request description, English and Russian. -->

# s3_copy: percent-encode the copy source

## English

**What was wrong.** `s3_copy` sent the source key in `x-amz-copy-source` unencoded, although S3 requires URL encoding. Keys containing `?`, `#` or `%` were refused.

**How it is checked.** The test compares the header value for a key with a space, `+`, `%`, `?`, `#` and a non-ASCII letter. `cargo test --locked --bins -- s3_transfer::tests::encoding` (run in `mcp/`).

**What changed.** Every byte of the key except letters, digits and `-_.~/` is encoded; keys with `?`, `#` and `%` are now accepted.

**Not verified.** Not tried against real S3.

## Русский

**Что было не так.** `s3_copy` передавал ключ источника в `x-amz-copy-source` без кодирования, хотя S3 требует URL-кодирование. Ключи с `?`, `#` и `%` отклонялись.

**Как проверяется.** Тест сравнивает значение заголовка для ключа с пробелом, `+`, `%`, `?`, `#` и буквой вне ASCII. `cargo test --locked --bins -- s3_transfer::tests::encoding` (из каталога `mcp/`).

**Что изменено.** Все байты ключа, кроме букв, цифр и `-_.~/`, кодируются; ключи с `?`, `#`, `%` теперь принимаются.

**Что не проверено.** С настоящим S3 не проверялось.
