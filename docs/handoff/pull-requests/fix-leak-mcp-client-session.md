<!-- Purpose: Pull request description, English and Russian. -->

# Close the MCP session after each request

## English

**Problem.** Each tool listing and tool call opened a session on the remote MCP server and never closed it.

**Change.** After the work, successful or not, the client sends `DELETE` with the `Mcp-Session-Id` header. The answer is ignored and the request is limited to 5 seconds. This adds one request per operation.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib mcp_remote::tests::sessions
```

Failure on the first commit:

```text
panicked at src/mcp_remote/tests/sessions.rs:82:5:
assertion `left == right` failed: [("POST", None), ("POST", Some("sid-1")), ("POST", Some("sid-1"))]
  left: Some(("POST", Some("sid-1")))
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Каждое получение списка инструментов и каждый вызов инструмента открывали сеанс на удалённом сервере MCP и не закрывали его.

**Изменение.** После работы, успешной или нет, клиент отправляет `DELETE` с заголовком `Mcp-Session-Id`. Ответ не учитывается, срок запроса ограничен 5 секундами. На каждую операцию приходится один дополнительный запрос.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib mcp_remote::tests::sessions
```

Вывод на первом commit:

```text
panicked at src/mcp_remote/tests/sessions.rs:82:5:
assertion `left == right` failed: [("POST", None), ("POST", Some("sid-1")), ("POST", Some("sid-1"))]
  left: Some(("POST", Some("sid-1")))
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
