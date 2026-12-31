<!-- Purpose: Pull request description, English and Russian. -->

# Say when an answer is truncated or entries were skipped

## English

**What was wrong.** Tools that walk a tree cut their answers silently at the walk or result limit and silently left out what could not be read. `compare_directories` could call partly read trees identical.

**How it is checked.** The tests cover an unreadable folder, the `grep` result limit and a small walk limit. The first commit adds the `Gaps` type and passes it through with reporting switched off, so that the tests build. `cargo test --locked --no-fail-fast --lib --bins -- stopped_by_its_budget tests::incomplete duplicate_groups_skips content_walk_stops inaccessible_or_invalid_text` (run in `mcp/`).

**What changed.** Answers carry `truncated` and `skipped_errors`; `compare_directories` does not call partly read trees identical.

**Not verified.** `glob`, `find` and `search` still cut their answers without saying so.

## Русский

**Что было не так.** Инструменты, обходящие дерево, молча обрезали ответ на пределе обхода или числа результатов и молча пропускали то, что не удалось прочитать. `compare_directories` мог назвать одинаковыми деревья, прочитанные не полностью.

**Как проверяется.** Тесты проверяют нечитаемый каталог, предел результатов `grep` и малый предел обхода. Первый commit добавляет тип `Gaps` и проводит его по коду без включения отчёта, чтобы тесты собирались. `cargo test --locked --no-fail-fast --lib --bins -- stopped_by_its_budget tests::incomplete duplicate_groups_skips content_walk_stops inaccessible_or_invalid_text` (из каталога `mcp/`).

**Что изменено.** Ответы содержат `truncated` и `skipped_errors`; `compare_directories` не называет одинаковыми деревья, прочитанные не полностью.

**Что не проверено.** `glob`, `find` и `search` по-прежнему обрезают ответ без признака.
