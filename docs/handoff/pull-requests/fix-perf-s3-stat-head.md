<!-- Purpose: Pull request description, English and Russian. -->

# Ask S3 about one key instead of listing the parent

## English

### Problem

`stat` for an object listed the whole parent prefix before every transfer and removal, up to 100 requests.

### Change

At most two requests: `ListObjectsV2` with prefix `key/` and `max-keys=1`, then `HeadObject`. A folder still wins over an object of the same name. Buckets are still found in the bucket list.

### How it is checked

Test `a_file_is_asked_about_by_its_own_key`, command `cargo test --features test-helpers,s3 --lib s3::`. It inspects the requests sent. It failed before the change.

### Not checked

A real S3 endpoint and S3-compatible servers; permission sets that allow listing but not `HeadObject`.

## Русский

### Что было не так

`stat` объекта перед каждой передачей и удалением перечисляла весь родительский prefix, до 100 запросов.

### Что изменено

Не более двух запросов: `ListObjectsV2` с prefix `ключ/` и `max-keys=1`, затем `HeadObject`. Каталог по-прежнему имеет преимущество перед одноимённым объектом. Бакеты ищутся в списке бакетов.

### Как проверяется

Тест `a_file_is_asked_about_by_its_own_key`, команда `cargo test --features test-helpers,s3 --lib s3::`. Тест смотрит, какие запросы отправлены. До изменения он не проходил.

### Что не проверено

Настоящий сервер S3 и совместимые с ним; права, разрешающие перечисление, но не `HeadObject`.
