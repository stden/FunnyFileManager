<!-- Purpose: Pull request description, English and Russian. -->

# Bound the folder statistics cache

## English

**Problem.** The cache of folder statistics kept an entry for every folder measured during the session, although an entry is reused for only 30 seconds.

**Change.** At most 256 folders are remembered. The oldest entry makes room for a new one.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib stats::cache
```

Failure on the first commit:

```text
panicked at src/stats/cache/tests.rs:28:5:
assertion `left == right` failed: cached folders
  left: 2000
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Кеш статистики каталогов хранил запись о каждом измеренном за сеанс каталоге, хотя запись используется повторно только 30 секунд.

**Изменение.** Хранится не более 256 каталогов. Новая запись вытесняет самую старую.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib stats::cache
```

Вывод на первом commit:

```text
panicked at src/stats/cache/tests.rs:28:5:
assertion `left == right` failed: cached folders
  left: 2000
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
