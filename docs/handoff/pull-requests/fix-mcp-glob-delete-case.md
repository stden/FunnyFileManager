<!-- Purpose: Pull request description, English and Russian. -->

# Pattern deletion and replacement should respect the host's case rules

## English

**What was wrong.** `delete_by_pattern` and the `name_pattern` filter of `replace` ignored letter case on every system. On Linux `keep.tmp` and `drop.TMP` differ in the case of the extension, yet the pattern `*.TMP` removed both files.

**How it is checked.** The tests pass `case_sensitive: true` and check that `keep.tmp` is neither removed nor rewritten. `cargo test --locked --bins -- tests::pattern_case` (run in `mcp/`).

**What changed.** A `case_sensitive` parameter was added. By default case counts where the file systems tell names apart by it: yes on Linux, no on macOS and Windows. `find`, `glob` and the `extension` filter are unchanged.

**Not verified.** The default on Linux changes; the tests were not run on Linux.

## Русский

**Что было не так.** `delete_by_pattern` и фильтр `name_pattern` в `replace` сравнивали имена без учёта регистра на всех системах. В Linux `keep.tmp` и `drop.TMP` различаются регистром расширения, а образец `*.TMP` удалял оба файла.

**Как проверяется.** Тесты задают `case_sensitive: true` и проверяют, что `keep.tmp` не удалён и не изменён. `cargo test --locked --bins -- tests::pattern_case` (из каталога `mcp/`).

**Что изменено.** Добавлен параметр `case_sensitive`. По умолчанию регистр учитывается там, где его различают файловые системы: в Linux да, в macOS и Windows нет. `find`, `glob` и фильтр `extension` не изменились.

**Что не проверено.** Поведение по умолчанию в Linux меняется; тесты на Linux не запускались.
