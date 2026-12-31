<!-- Purpose: Pull request description, English and Russian. -->

# grep: bound the number of matches and the line length

## English

**What was wrong.** The size of a `grep` answer was unbounded: any `max_results` was accepted and matching lines were returned whole. One line in the test came back as 400,007 bytes.

**How it is checked.** The tests check that a long line is cut and that no more than 1000 of 1500 matches are returned. `cargo test --locked --bins -- tests::grep_limits` (run in `mcp/`).

**What changed.** An answer holds at most 1000 matches; a line is cut at 2000 characters and marked `content_truncated`. Files over 10 MiB were already skipped.

**Not verified.** This branch does not report that the list of matches was cut.

## Русский

**Что было не так.** Размер ответа `grep` не был ограничен: принимался любой `max_results`, а совпавшие строки возвращались целиком. Одна строка из теста давала 400 007 байт.

**Как проверяется.** Тесты проверяют, что длинная строка обрезается и что из 1500 совпадений возвращается не больше 1000. `cargo test --locked --bins -- tests::grep_limits` (из каталога `mcp/`).

**Что изменено.** Ответ содержит не больше 1000 совпадений, строка обрезается до 2000 символов и помечается `content_truncated`. Файлы больше 10 МиБ пропускались и раньше.

**Что не проверено.** Признак обрезки списка совпадений эта ветка не добавляет.
