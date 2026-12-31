<!-- Purpose: Pull request description, English and Russian. -->

# Give up on endless pages of MCP tools

## English

**Problem.** A server that returned a new `nextCursor` with every page of `tools/list` kept the client collecting pages without end.

**Change.** The client reads at most 100 pages and then reports an error.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib mcp_remote::tests::tool_pages
```

Failure on the first commit:

```text
panicked at src/mcp_remote/tests/tool_pages.rs:36:5:
5000 pages collected: the test gave up
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Сервер, возвращающий новый `nextCursor` с каждой страницей `tools/list`, заставлял клиент собирать страницы бесконечно.

**Изменение.** Клиент читает не более 100 страниц, затем сообщает об ошибке.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib mcp_remote::tests::tool_pages
```

Вывод на первом commit:

```text
panicked at src/mcp_remote/tests/tool_pages.rs:36:5:
5000 pages collected: the test gave up
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.
