<!-- Purpose: Pull request description, English and Russian. -->

# Drop HTTP clients that stall inside a request body

## English

**Problem.** A client that sent the headers and part of the body and then went silent kept its socket and task until the server stopped.

**Change.** The body now fails after 30 seconds without a new piece (`mcp/src/http/body.rs`). A slow client that keeps sending is not cut off, and the running time of a tool is not limited.

**Test.** The first commit adds the test and fails; the second makes it pass. Run in `mcp/`:

```sh
cargo test --locked --bins http::tests::stalled_body
```

Failure on the first commit:

```text
panicked at src/http/tests/stalled_body.rs:63:5:
still connected after an hour
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Клиент, который прислал заголовки и часть тела запроса и замолчал, удерживал сокет и задачу до остановки сервера.

**Изменение.** Теперь чтение тела завершается ошибкой, если 30 секунд не приходит новая часть (`mcp/src/http/body.rs`). Медленный клиент, который продолжает передачу, не отключается; время работы инструмента не ограничено.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда в каталоге `mcp/`:

```sh
cargo test --locked --bins http::tests::stalled_body
```

Вывод на первом commit:

```text
panicked at src/http/tests/stalled_body.rs:63:5:
still connected after an hour
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
