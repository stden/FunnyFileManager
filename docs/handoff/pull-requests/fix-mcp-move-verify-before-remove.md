<!-- Purpose: Pull request description, English and Russian. -->

# Cross-device move must not delete a source that changed after copying

## English

**What was wrong.** A move across file systems copies the tree and then removes the source. A file changed after it was copied was removed because a copy of the same name existed, and the change was lost.

**How it is checked.** The test changes a source file after copying and requires it to stay. `cargo test --locked --bins -- a_file_changed_after_the_copy` (run in `mcp/`).

**What changed.** Entry kind, link target and file contents are compared before removal. Entries that differ stay and are reported. The price is deliberate: a move across file systems reads both source and copy once more.

**Not verified.** A change between the comparison and the removal goes unnoticed. No real pair of file systems was used.

## Русский

**Что было не так.** Перенос между файловыми системами копирует дерево, а потом удаляет источник. Файл, изменённый после копирования, удалялся, потому что копия с тем же именем существовала, и изменения терялись.

**Как проверяется.** Тест изменяет файл источника после копирования и требует, чтобы он остался на месте. `cargo test --locked --bins -- a_file_changed_after_the_copy` (из каталога `mcp/`).

**Что изменено.** Перед удалением сравниваются тип записи, цель ссылки и содержимое файлов. Разошедшиеся записи остаются и попадают в отчёт. Это осознанная цена: при переносе между файловыми системами источник и копия читаются ещё раз.

**Что не проверено.** Изменение между сравнением и удалением не обнаруживается. Две настоящие файловые системы не использовались.
