<!-- Purpose: Pull request description, English and Russian. -->

# find_duplicates: hard links are one file, not copies

## English

**What was wrong.** `find_duplicates` counted two names of one inode as two copies. The report overstated the reclaimable space: removing such a copy frees nothing.

**How it is checked.** The test creates a file, a hard link to it, a real copy and a separate pair of names of one inode, and expects one group of two files with 10 reclaimable bytes. `cargo test --locked --bins -- hard_links_to_one_file` (run in `mcp/`).

**What changed.** Names are merged by device and inode before hashing; the other names are listed in the group's `hard_links` field.

**Not verified.** Windows behaves as before. Links whose other names lie outside the walk are not detected.

## Русский

**Что было не так.** `find_duplicates` считал два имени одного inode двумя копиями. Отчёт завышал освобождаемое место: удаление такой копии не освобождает ничего.

**Как проверяется.** Тест создаёт файл, жёсткую ссылку на него, настоящую копию и отдельную пару имён одного inode и ожидает одну группу из двух файлов и 10 освобождаемых байт. `cargo test --locked --bins -- hard_links_to_one_file` (из каталога `mcp/`).

**Что изменено.** До вычисления хэшей имена объединяются по паре «устройство и inode»; остальные имена перечислены в поле `hard_links` группы.

**Что не проверено.** В Windows поведение прежнее. Ссылки с именами вне обхода не учитываются.
