<!-- Purpose: Pull request description, English and Russian. -->

# HTTP: refuse foreign origins and time out stalled headers

## English

**What was wrong.** `rmcp` checks `Origin` only when an allow list is configured, so by default a request from a foreign web page reached the protocol handler. The connection had no timer, so a client that never finished its headers held it indefinitely.

**How it is checked.** The tests send a foreign `Origin` and stop half-way through the headers under a paused clock. `cargo test --locked --bins -- http::tests::limits` (run in `mcp/`).

**What changed.** A request with an unlisted `Origin` gets 403 before the token check; headers have 30 seconds. `/health` answers as before.

**Not verified.** Not tried with a real browser.

## Русский

**Что было не так.** `rmcp` проверяет `Origin`, только если список разрешённых непуст, поэтому в настройке по умолчанию запрос со страницы чужого сайта доходил до обработчика протокола. У соединения не было таймера, и клиент, не дославший заголовки, удерживал его без ограничения по времени.

**Как проверяется.** Тесты отправляют чужой `Origin` и останавливаются на середине заголовков при виртуальном времени. `cargo test --locked --bins -- http::tests::limits` (из каталога `mcp/`).

**Что изменено.** Запрос с неразрешённым `Origin` получает 403 до проверки token; на заголовки отведено 30 секунд. `/health` отвечает, как раньше.

**Что не проверено.** С настоящим браузером не проверялось.
