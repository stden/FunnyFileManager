<!-- Purpose: Pull request description, English and Russian. -->

# Remove a new file after a failed FTP upload

## English

**Problem.** An upload that failed halfway left the partial file on the server.

**Change.** If the upload created the file itself (`WriteMode::CreateNew`), `DELE` is sent after a failure. An overwritten file is never deleted.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib remote::ftp::tests::partial
```

Failure on the first commit:

```text
panicked at src/remote/ftp/tests/partial.rs:33:5:
assertion `left == right` failed
  left: ["new.txt"]
```

After a lost connection the file cannot be removed. Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Прерванная передача оставляла на сервере недописанный файл.

**Изменение.** Если файл создала сама передача (`WriteMode::CreateNew`), после ошибки отправляется `DELE`. Перезаписываемый файл никогда не удаляется.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib remote::ftp::tests::partial
```

Вывод на первом commit:

```text
panicked at src/remote/ftp/tests/partial.rs:33:5:
assertion `left == right` failed
  left: ["new.txt"]
```

После обрыва связи удалить файл невозможно. Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
