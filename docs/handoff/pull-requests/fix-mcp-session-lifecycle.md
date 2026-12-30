<!-- Purpose: Pull request description, English and Russian. -->

# Expire abandoned FFM sessions and wait for their processes

## English

**What was wrong.** FFM sessions were released only by an explicit `close`: four abandoned ones took every slot. A child was not waited for after a broken exchange, and sessions were not closed when the server stopped. The identifiers `ffm-<pid>-<n>` were easy to guess, and a request's deadline started before it got its turn.

**How it is checked.** The tests check each of these cases, some of them with real child processes. `cargo test --locked --bins -- automation::registry::tests::lifetime` (run in `mcp/`).

**What changed.** A session without requests for 15 minutes is closed; processes are waited for; all sessions are closed when the server stops; the identifier is random; waiting for a turn and for the answer have separate deadlines. The changes share the session registry code.

**Not verified.** Not tried with a real `ffm`. A session is not bound to an HTTP client.

## Русский

**Что было не так.** Сеансы FFM освобождались только явным `close`: четыре брошенных сеанса занимали все места. Завершения дочернего процесса после сбоя обмена не дожидались, при остановке сервера сеансы не закрывались. Идентификаторы `ffm-<pid>-<n>` легко угадать, а срок запроса отсчитывался до того, как подходила его очередь.

**Как проверяется.** Тесты проверяют каждый из этих случаев, в том числе с настоящими дочерними процессами. `cargo test --locked --bins -- automation::registry::tests::lifetime` (из каталога `mcp/`).

**Что изменено.** Сеанс без запросов 15 минут закрывается; завершения процессов дожидаются; при остановке сервера закрываются все сеансы; идентификатор случайный; ожидание очереди и ответ имеют отдельные сроки. Эти изменения связаны общим кодом реестра сеансов.

**Что не проверено.** С настоящим `ffm` не проверялось. Сеанс не привязан к клиенту HTTP.
