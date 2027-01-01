<!-- Purpose: Pull request description, English and Russian. -->

# view_file: refuse FIFOs and other non-regular files

## English

**What was wrong.** `view_file` did not check the file type. Opening a FIFO that nobody writes to never returns, so the call hung and kept a server thread.

**How it is checked.** The test creates a FIFO and waits at most 10 seconds for an answer; without the fix none arrives. `cargo test --locked --bins -- viewing_a_fifo` (run in `mcp/`).

**What changed.** The file is opened with `O_NONBLOCK`, its type is checked on the open handle, anything but a regular file is refused and the read is limited to 10 MiB. The `fs` feature of `rustix` provides the flag.

**Not verified.** The test runs on Unix only.

## Русский

**Что было не так.** `view_file` не проверял тип файла. Открытие FIFO, в который никто не пишет, не завершается, поэтому вызов зависал и занимал поток сервера.

**Как проверяется.** Тест создаёт FIFO и ждёт ответа не дольше 10 секунд; без исправления ответа нет. `cargo test --locked --bins -- viewing_a_fifo` (из каталога `mcp/`).

**Что изменено.** Файл открывается с `O_NONBLOCK`, тип проверяется по открытому дескриптору, всё кроме обычных файлов отклоняется, чтение ограничено 10 МиБ. Для флага добавлен feature `fs` у `rustix`.

**Что не проверено.** Тест выполняется только на Unix.
