<!-- Purpose: Pull request description, English and Russian. -->

# Report an S3 listing cut off by the page limit

## English

### Problem

`collect_pages` stopped after 100 pages and returned `Ok`. The panel showed an incomplete folder, and operations on the whole folder reached only part of it.

### Change

The listing now fails with `S3 listing is incomplete`. A folder with more than 100,000 entries therefore does not open. An empty or repeated continuation token still ends the listing without an error, as before.

### How it is checked

Test `a_listing_cut_off_by_the_page_limit_is_an_error`, command `cargo test --features test-helpers,s3 --lib s3::tests::list`. It replays 100 truncated pages. It failed before the change.

### Not checked

A real S3 endpoint; the tests use `StaticReplayClient`.

## Русский

### Что было не так

`collect_pages` останавливалась после 100 страниц и возвращала `Ok`. В панели был неполный каталог, а операции над всем каталогом затрагивали только часть.

### Что изменено

Такой список теперь завершается ошибкой `S3 listing is incomplete`. Поэтому каталог, в котором больше 100 000 записей, не открывается. Пустой или повторяющийся continuation token по-прежнему заканчивает список без ошибки.

### Как проверяется

Тест `a_listing_cut_off_by_the_page_limit_is_an_error`, команда `cargo test --features test-helpers,s3 --lib s3::tests::list`. Тест воспроизводит 100 обрезанных страниц. До изменения он не проходил.

### Что не проверено

Настоящий сервер S3: тесты используют `StaticReplayClient`.
