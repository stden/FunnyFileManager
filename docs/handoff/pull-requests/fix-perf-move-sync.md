<!-- Purpose: Pull request description, English and Russian. -->

# Flush the copy before a move removes its source

## English

### Problem

A move across filesystems removed the source without any `fsync` of the copy, so a power cut could lose both.

### Change

`fsync` for every copied entry and one `sync_all` on the destination folder before the first removal; a failure keeps the source. Filesystems without `fsync` and unreadable copies are passed over. Nothing is flushed on Windows. Moves get slower; the cost has not been measured.

### How it is checked

Test `every_copied_file_and_folder_is_synced_before_anything_is_removed`, command `cargo test --features test-helpers,s3 --lib ops::file::remove_moved::`. It records the order of flushes and removals. It failed before the change.

### Not checked

A real power cut; network filesystems; the Linux and Windows builds; the slowdown.

## Русский

### Что было не так

Перемещение между файловыми системами удаляло источник без `fsync` копии, и отключение питания могло уничтожить оба экземпляра.

### Что изменено

`fsync` для каждой скопированной записи и один `sync_all` для каталога назначения до первого удаления; при ошибке источник остаётся. Файловые системы без `fsync` и нечитаемые копии пропускаются. В Windows сброс не выполняется. Перемещение стало медленнее; величина не измерялась.

### Как проверяется

Тест `every_copied_file_and_folder_is_synced_before_anything_is_removed`, команда `cargo test --features test-helpers,s3 --lib ops::file::remove_moved::`. Тест записывает порядок сбросов и удалений. До изменения он не проходил.

### Что не проверено

Настоящее отключение питания; сетевые файловые системы; сборка в Linux и Windows; величина замедления.
