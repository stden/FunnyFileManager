<!-- Purpose: Pull request description, English and Russian. -->

# Bound the git status cache

## English

**Problem.** The cache of `git status` results kept an entry for every repository visited during the session.

**Change.** At most 4096 repositories are remembered. The oldest entry makes room for a new one.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib git::dirty::tests_cache::visiting
```

Failure on the first commit:

```text
panicked at src/git/dirty/tests_cache.rs:88:5:
assertion `left == right` failed: cached repositories
  left: 10000
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Кеш результатов `git status` хранил запись о каждом репозитории, посещённом за сеанс.

**Изменение.** Хранится не более 4096 репозиториев. Новая запись вытесняет самую старую.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib git::dirty::tests_cache::visiting
```

Вывод на первом commit:

```text
panicked at src/git/dirty/tests_cache.rs:88:5:
assertion `left == right` failed: cached repositories
  left: 10000
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
