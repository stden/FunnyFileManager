<!-- Purpose: Pull request description, English and Russian. -->

# Stop LSP readers once the server is gone

## English

**Problem.** Closing a language server joins the threads that read its stdout and stderr. A helper that the server had started in a session of its own survived the kill and held the pipes open, so closing waited for as long as the helper lived.

**Change.** The readers wait for data or for a stop signal (`src/lsp/process/stop.rs`). After the signal they read what is left in the pipe, at most 1 MiB, and end. This enables the `event` feature of `rustix`. The helper itself keeps running.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib lsp::process::tests_detached
```

Failure on the first commit:

```text
panicked at src/lsp/process/tests_detached.rs:49:5:
assertion `left == right` failed: closing waited for the detached helper
  left: Err(Timeout)
```

The non-Unix version of `Stop` has not been compiled for Windows. On the test machine 32 existing `lsp` tests fail with and without this change, because they start `python` and only `python3` is installed. Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** При закрытии языкового сервера программа ждёт завершения потоков, читающих его stdout и stderr. Программа, которую сервер запустил в отдельном сеансе, переживала завершение сервера и удерживала pipe открытыми, поэтому закрытие длилось столько же, сколько жила эта программа.

**Изменение.** Потоки чтения ждут данных или сигнала остановки (`src/lsp/process/stop.rs`). После сигнала они дочитывают остаток из pipe, не более 1 MiB, и завершаются. Для этого включён feature `event` библиотеки `rustix`. Сама отделившаяся программа продолжает работать.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib lsp::process::tests_detached
```

Вывод на первом commit:

```text
panicked at src/lsp/process/tests_detached.rs:49:5:
assertion `left == right` failed: closing waited for the detached helper
  left: Err(Timeout)
```

Вариант `Stop` не для Unix под Windows не компилировался. На машине, где шла проверка, 32 существующих теста `lsp` падают и с этим изменением, и без него: они запускают `python`, а установлен только `python3`. Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
