<!-- Purpose: Pull request description, English and Russian. -->

# Count a hard-linked file once in folder sizes

## English

### Problem

The folder walk added a file once for every name: 907 bytes instead of 307 in the test.

### Change

On Unix the first name met gets the size, as in `du` and in the allocated-space scan. A file shared by two subfolders is charged to the one walked first. Windows is unchanged.

### How it is checked

Test `a_hard_linked_file_is_sized_once`, command `cargo test --features test-helpers,s3 --lib stats::`. It links one file into three places. It failed before the change.

### Not checked

Linux and Windows builds.

## Русский

### Что было не так

Обход каталога складывал файл столько раз, сколько у него имён: 907 байт вместо 307 в тесте.

### Что изменено

В Unix размер достаётся первому встреченному имени, как в `du` и в подсчёте занятых блоков. Общий файл двух подкаталогов приписывается тому, который обошли первым. Windows не изменён.

### Как проверяется

Тест `a_hard_linked_file_is_sized_once`, команда `cargo test --features test-helpers,s3 --lib stats::`. Тест создаёт три имени одного файла. До изменения он не проходил.

### Что не проверено

Сборка в Linux и Windows.
