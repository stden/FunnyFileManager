<!-- Purpose: Pull request description, English and Russian. -->

# Remove a new file after a failed SFTP upload

## English

**Problem.** An upload that failed halfway left the partial file on the server.

**Change.** If the upload created the file itself (`WriteMode::CreateNew`), the file is closed and removed after a failure. An overwritten file or a name that was already taken is not removed.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib remote::sftp::filesystem::tests_fake::tests_partial
```

Failure on the first commit:

```text
panicked at src/remote/sftp/filesystem/tests_fake/tests_partial.rs:53:5:
assertion `left == right` failed
  left: ["/work/new.txt"]
```

The tests use the in-memory SFTP implementation, not a real server. After a lost connection the file cannot be removed. Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Прерванная передача оставляла на сервере недописанный файл.

**Изменение.** Если файл создала сама передача (`WriteMode::CreateNew`), после ошибки он закрывается и удаляется. Перезаписываемый файл и файл с уже занятым именем не удаляются.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib remote::sftp::filesystem::tests_fake::tests_partial
```

Вывод на первом commit:

```text
panicked at src/remote/sftp/filesystem/tests_fake/tests_partial.rs:53:5:
assertion `left == right` failed
  left: ["/work/new.txt"]
```

Тесты используют реализацию SFTP в памяти, а не настоящий сервер. После обрыва связи удалить файл невозможно. Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
