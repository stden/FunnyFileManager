<!-- Purpose: Pull request description, English and Russian. -->

# Bookmarks must survive read and write errors

## English

**What was wrong.** A failure to read or parse `bookmarks.json` counted as an empty list, so the next write destroyed every bookmark. A first write that failed half-way left a truncated file.

**How it is checked.** The tests use a temporary directory: a damaged file must be unchanged after a write attempt, and a failed first write must leave no file. `cargo test --locked --bins -- tools::bookmarks::storage::tests` (run in `mcp/`).

**What changed.** Only a missing file counts as empty; other errors reach the caller. A new file is filled in a temporary file and renamed without replacing an existing one.

**Not verified.** Two concurrent `set_bookmark` calls can still lose one change. The tests that override `HOME` were not run locally.

## Русский

**Что было не так.** Ошибка чтения или разбора `bookmarks.json` считалась пустым списком, и следующая запись уничтожала все закладки. Прерванная первая запись оставляла обрезанный файл.

**Как проверяется.** Тесты работают во временном каталоге: повреждённый файл после попытки записи должен остаться прежним, а неудавшаяся первая запись не должна оставлять файл. `cargo test --locked --bins -- tools::bookmarks::storage::tests` (из каталога `mcp/`).

**Что изменено.** Пустым считается только отсутствующий файл, остальные ошибки возвращаются вызывающему. Новый файл заполняется во временном файле и переименовывается без замены существующего.

**Что не проверено.** Два одновременных `set_bookmark` по-прежнему могут потерять одно изменение. Тесты, подменяющие `HOME`, локально не запускались.
