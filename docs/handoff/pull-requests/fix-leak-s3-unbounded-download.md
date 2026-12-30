<!-- Purpose: Pull request description, English and Russian. -->

# Stop reading an S3 body at the download limit

## English

**Problem.** The 100 MiB limit was checked against `Content-Length` and again after the whole body was in memory. A server that sends no length could fill the memory.

**Change.** The body is read in pieces and refused as soon as it passes the limit (`src/s3/body.rs`). Both download paths use the same function.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers,s3 --lib s3::tests::unknown_length
```

Failure on the first commit:

```text
panicked at src/s3/tests/unknown_length.rs:65:5:
67108864 of 67108864 bytes read with a limit of 65536
```

The test goes through `src/s3/transfer.rs`; the path in `src/s3/remote_fs/ops.rs` has no test of its own for a body without a length. Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Предел 100 MiB сравнивался с `Content-Length`, а затем проверялся, когда всё тело уже было в памяти. Сервер, не сообщающий длину, мог занять всю память.

**Изменение.** Тело читается частями, и чтение прекращается, как только предел превышен (`src/s3/body.rs`). Оба пути загрузки используют одну функцию.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers,s3 --lib s3::tests::unknown_length
```

Вывод на первом commit:

```text
panicked at src/s3/tests/unknown_length.rs:65:5:
67108864 of 67108864 bytes read with a limit of 65536
```

Тест проходит через `src/s3/transfer.rs`; для пути в `src/s3/remote_fs/ops.rs` отдельного теста с телом без длины нет. Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
