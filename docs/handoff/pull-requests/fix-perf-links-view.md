<!-- Purpose: Pull request description, English and Russian. -->

# Fill the Links view from the listed rows

## English

### Problem

The `Links` view called `symlink_metadata` and `read_link` for every row although `DirEntry` already holds the link count.

### Change

On Unix the count comes from the row; only symbolic links are read, and rows without a count are still queried. Windows is unchanged. The `Owners` view is not changed: the row has no group id.

### How it is checked

Test `the_links_view_does_not_query_rows_the_listing_already_answered`, command `cargo test --features test-helpers,s3 --lib ops::panel_details::`. It counts the metadata queries. It failed before the change.

### Not checked

The Windows build; time saved on a large folder.

## Русский

### Что было не так

Вид `Links` вызывал `symlink_metadata` и `read_link` для каждой строки, хотя число ссылок уже есть в `DirEntry`.

### Что изменено

В Unix число берётся из строки; читаются только символические ссылки, а строки без числа по-прежнему запрашиваются. Windows не изменён. Вид `Owners` не менялся: в строке нет идентификатора группы.

### Как проверяется

Тест `the_links_view_does_not_query_rows_the_listing_already_answered`, команда `cargo test --features test-helpers,s3 --lib ops::panel_details::`. Тест считает запросы метаданных. До изменения он не проходил.

### Что не проверено

Сборка в Windows; выигрыш по времени на большом каталоге.
