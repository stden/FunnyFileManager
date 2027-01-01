<!-- Purpose: Pull request description, English and Russian. -->

# Move must not replace a destination that appears after the check

## English

**What was wrong.** A move checked that the destination did not exist and then called `fs::rename`, which replaces an existing file. A file appearing between the check and the rename was destroyed.

**How it is checked.** The test renames onto an existing destination and expects `AlreadyExists`. `cargo test --locked --bins -- a_destination_that_appeared_after` (run in `mcp/`).

**What changed.** Linux and macOS use `renameat_with` with `NOREPLACE` from `rustix`. Where the file system does not support it, a plain `rename` runs.

**Not verified.** Other systems rely on the check alone. The Linux build was not run locally.

## Русский

**Что было не так.** Перемещение проверяло, что назначения нет, а потом вызывало `fs::rename`, который заменяет существующий файл. Файл, появившийся между проверкой и переименованием, уничтожался.

**Как проверяется.** Тест вызывает переименование при уже существующем назначении и ожидает `AlreadyExists`. `cargo test --locked --bins -- a_destination_that_appeared_after` (из каталога `mcp/`).

**Что изменено.** В Linux и macOS используется `renameat_with` с `NOREPLACE` из `rustix`. Если файловая система этого не поддерживает, выполняется обычный `rename`.

**Что не проверено.** На других системах защищает только проверка. Сборка для Linux локально не выполнялась.
