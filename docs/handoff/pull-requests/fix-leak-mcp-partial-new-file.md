<!-- Purpose: Pull request description, English and Russian. -->

# Remove a new file whose write failed

## English

**Problem.** `create_file` and `write_file` created the file first. If the write then failed, for example on a full disk, the truncated file stayed and a repeated `create_file` was refused.

**Change.** Both tools use `fsops::write_new`, which removes the file it created when the write fails. A file that already existed is not touched.

**Test.** The first commit adds the test and fails; the second makes it pass. Run in `mcp/`:

```sh
cargo test --locked --bins fsops::tests::creating
```

Failure on the first commit:

```text
panicked at src/fsops/tests/creating.rs:18:5:
a truncated file was left behind
```

`s3_download` has its own copy of this code and is not changed here. Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** `create_file` и `write_file` сначала создавали файл. Если запись затем не удавалась, например на заполненном диске, обрезанный файл оставался, и повторный `create_file` получал отказ.

**Изменение.** Оба инструмента используют `fsops::write_new`: при ошибке записи функция удаляет созданный ею файл. Файл, который уже существовал, не затрагивается.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда в каталоге `mcp/`:

```sh
cargo test --locked --bins fsops::tests::creating
```

Вывод на первом commit:

```text
panicked at src/fsops/tests/creating.rs:18:5:
a truncated file was left behind
```

В `s3_download` есть собственная копия этого кода, здесь она не изменена. Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
