<!-- Purpose: Pull request description, English and Russian. -->

# Remove the staging folder of a failed Jira export

## English

**Problem.** A snapshot that could not be written or renamed left its `.{date}.tmp` folder. The next export with the same name was then refused.

**Change.** The staging folder is removed when writing or renaming fails.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib jira::tests::export_staging
```

Failure on the first commit:

```text
panicked at src/jira/tests/export_staging.rs:41:5:
assertion `left == right` failed
  left: ["such.tmp"]
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Снимок, который не удалось записать или переименовать, оставлял каталог `.{дата}.tmp`. Следующий экспорт с тем же именем получал отказ.

**Изменение.** При ошибке записи или переименования промежуточный каталог удаляется.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib jira::tests::export_staging
```

Вывод на первом commit:

```text
panicked at src/jira/tests/export_staging.rs:41:5:
assertion `left == right` failed
  left: ["such.tmp"]
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
