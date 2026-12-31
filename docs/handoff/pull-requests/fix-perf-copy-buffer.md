<!-- Purpose: Pull request description, English and Russian. -->

# Write copied files in buffer-sized pieces outside Linux

## English

### Problem

Outside Linux `copy_in_chunks` called `io::copy` on a `Take` over a `BufReader`. The `BufReader` specialisation is lost there, so the data was written 8 KiB per call: 1,153 writes for a 9 MiB file in the test.

### Change

A read-write loop with one buffer of 8 KiB to 1 MiB, chosen by file size. Progress is reported every 4 MiB, as before. The Linux `copy_file_range` path is unchanged.

### How it is checked

Test `a_big_file_is_written_in_buffer_sized_pieces`, command `cargo test --features test-helpers,s3 --lib utils::copy_file::`. It counts the sizes of the writes. It failed before the change.

### Not checked

Throughput on Windows and on network filesystems. The Linux build of this change.

## Русский

### Что было не так

Вне Linux `copy_in_chunks` вызывала `io::copy` для `Take` поверх `BufReader`. Специализация `BufReader` при этом теряется, и данные записывались по 8 КиБ за вызов: 1153 записи для файла в 9 МиБ в тесте.

### Что изменено

Свой цикл чтения и записи с одним буфером от 8 КиБ до 1 МиБ по размеру файла. О ходе копирования сообщается, как и прежде, через каждые 4 МиБ. Путь Linux с `copy_file_range` не изменён.

### Как проверяется

Тест `a_big_file_is_written_in_buffer_sized_pieces`, команда `cargo test --features test-helpers,s3 --lib utils::copy_file::`. Тест считает размеры записей. До изменения он не проходил.

### Что не проверено

Скорость в Windows и на сетевых файловых системах. Сборка этого изменения в Linux.
