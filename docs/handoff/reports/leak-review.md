<!-- Purpose: Report handed over with the review branches. -->

# Утечки ресурсов в FunnyFileManager

Рабочая копия: `FunnyFileManager-leaks`, ветка `fix/resource-leaks`, исходный commit `06daa1c`. Состояние со всеми исправлениями сразу сохранено на ней одним подписанным commit; каждое исправление вынесено в свою ветку от `main` (сначала commit с падающим тестом, затем commit с исправлением). Push не делался. Перечень веток: `leak-branches.json`, описания для pull request: `pr-descriptions/fix-leak-*.md`.
Номера строк в поле «Место» относятся к исходному commit.

**Итог:** подтверждено тестами и исправлено 15 утечек, для 13 из них созданы ветки, 2 (пункты 1 и 4) покрыты ветками области `mcp`; не подтверждено 6. Каждый тест запускался дважды: до исправления (падает) и после (проходит).

Для трёх находок (3, 4, 12) перед тестом код был выделен в отдельную функцию без изменения поведения, иначе отказ нельзя было воспроизвести; тест падал уже на выделенной функции со старой логикой.

## Подтверждено и исправлено

### 1. MCP по HTTP: соединение молчащего клиента живёт вечно
- **Ветка:** покрыто веткой `fix/mcp-http-origin-and-timeout`, отдельной нет. Там тот же `header_read_timeout` 30 с с таймером. Наш тест с keep-alive показывает, что этот срок ограничивает и простой keep-alive между запросами, поэтому отличия не осталось.
- **Ресурс:** сокет и задача tokio.
- **Место:** `mcp/src/http.rs:104`.
- **Сценарий:** клиент подключился и ничего не прислал, остановился посреди заголовков или оставил keep-alive без запросов. У hyper не был задан таймер, поэтому его срок ожидания заголовков не действовал.
- **Тесты:** `http::tests::idle::a_client_that_never_sends_a_request_is_disconnected`, `a_client_that_stops_inside_the_headers_is_disconnected`, `an_idle_keep_alive_connection_is_closed` (виртуальные часы tokio).
- **До:** `panicked at src/http/tests/idle.rs: still connected after an hour` (все три).
- **Исправление:** `TokioTimer` и срок 30 с. На передачу ответа срок не действует.
- **После:** проходят.

### 2. MCP по HTTP: клиент остановился посреди тела запроса
- **Ветка:** `fix/leak-http-stalled-body`. Содержит только срок между частями тела; тест там называется `http::tests::stalled_body::a_client_that_stops_inside_the_body_is_disconnected`.
- **Ресурс:** сокет и задача tokio.
- **Место:** `mcp/src/http/middleware.rs:111` (тело читает rmcp, без срока).
- **Тест:** `http::tests::idle::a_client_that_stops_inside_the_body_is_disconnected`.
- **До:** `still connected after an hour`.
- **Исправление:** обёртка `Paced` (`mcp/src/http/body.rs`): не более 30 с между частями тела. Длительность работы самого инструмента не ограничена.
- **После:** проходит.

### 3. MCP: обрезанный новый файл после ошибки записи
- **Ветка:** `fix/leak-mcp-partial-new-file`. Содержит `create_file` и `write_file`; путь `s3_download` в неё не входит, потому что в области `mcp` он уже пишет через временный файл.
- **Ресурс:** файл на диске.
- **Место:** `mcp/src/tools/writing.rs:72, 97`, `mcp/src/tools/s3_transfer.rs:197`.
- **Сценарий:** файл создан, затем запись не удалась (кончилось место). Обрезок оставался, и повторный `create_file` отказывал.
- **Тест:** `fsops::tests::creating::a_failed_write_leaves_no_partial_new_file`.
- **До:** `a truncated file was left behind`.
- **Исправление:** общая функция `fsops::write_new` удаляет созданный ею файл при ошибке; чужой файл не трогает (отдельный тест).
- **После:** проходит.

### 4. MCP: `s3_download` читает тело неизвестной длины без предела
- **Ветка:** покрыто веткой `fix/mcp-s3-download-bounds`, отдельной нет. Там `save_download` пишет во временный файл частями и останавливается на пределе (`mcp/src/tools/s3_transfer/download.rs`).
- **Ресурс:** память.
- **Место:** `mcp/src/tools/s3_transfer.rs:74`.
- **Сценарий:** сервер не прислал `Content-Length`; предел 512 MiB проверялся только после чтения всего тела.
- **Тест:** `tools::s3_transfer::body::tests::a_body_of_unknown_length_is_not_read_past_the_limit`.
- **До:** `1024 chunks read, the limit is 4`.
- **Исправление:** чтение частями с остановкой на пределе.
- **После:** проходит.

### 5. Основная программа: то же при загрузке из S3
- **Ветка:** `fix/leak-s3-unbounded-download`
- **Ресурс:** память.
- **Место:** `src/s3/transfer.rs:44`, `src/s3/remote_fs/ops.rs:77`.
- **Тест:** `s3::tests::unknown_length::download_of_unknown_length_stops_at_the_limit` (сервер на 127.0.0.1).
- **До:** `67108864 of 67108864 bytes read with a limit of 65536`.
- **Исправление:** общая функция `src/s3/body.rs::read_limited`. Тест проходит через `transfer.rs`; путь `ops.rs` вызывает ту же функцию, но отдельного теста на него нет.
- **После:** проходит.

### 6. Вывод команды `:` копится в памяти без предела
- **Ветка:** `fix/leak-shell-output-memory`
- **Ресурс:** память.
- **Место:** `src/ops/shell/pipes.rs:50`; этим же кодом пользуется обновление пакетов.
- **Сценарий:** `:yes` за 10 секунд до срока успевает занять гигабайты.
- **Тест:** `ops::shell::pipes::tests::output_past_the_limit_is_read_to_the_end_but_not_kept_in_memory`.
- **До:** `50334720 of 50334720 bytes kept, at most 16778240 expected`.
- **Исправление:** хранятся первые 16 MiB каждого потока и пометка об усечении; остальное читается и отбрасывается, поэтому программа не блокируется. Поток чтения по-прежнему завершается, когда получателя нет (отдельный тест).
- **После:** проходит.
- **Изменение поведения:** вывод больше 16 MiB теперь усекается.

### 7. Автодополнение fish: после срока остаются внуки
- **Ветка:** `fix/leak-fish-grandchildren`
- **Ресурс:** процессы.
- **Место:** `src/complete/fish.rs:111`.
- **Сценарий:** скрипт дополнения запустил программу и завис; завершался только сам fish.
- **Тест:** `complete::fish::tests::timed_out_fish_takes_the_programs_it_started_with_it` (смерть внука видна как конец FIFO).
- **До:** `the helper outlived the timed-out fish, left: Err(Timeout)`.
- **Исправление:** своя группа процессов и завершение всей группы (Unix).
- **После:** проходит.

### 8. Закрытие языкового сервера зависает
- **Ветка:** `fix/leak-lsp-close-hang`
- **Ресурс:** потоки чтения, дескрипторы и закрывающий поток.
- **Место:** `src/lsp/process.rs:170, 175`.
- **Сценарий:** сервер запустил программу в отдельном сеансе (`setsid`), она унаследовала stdout и stderr. Завершение группы её не затрагивает, pipe не закрывается, `join` ждёт всю её жизнь.
- **Тест:** `lsp::process::tests_detached::closing_a_server_does_not_wait_for_a_detached_helper_holding_its_pipes`.
- **До:** `closing waited for the detached helper, left: Err(Timeout)`.
- **Исправление:** `src/lsp/process/stop.rs`: потоки ждут данных или сигнала остановки через безопасный `rustix::event::poll`; оставшееся в pipe дочитывается (не более 1 MiB). В `Cargo.toml` включён feature `event` у rustix; `Cargo.lock` не изменился.
- **После:** проходит. Дополнительно проверено, что последнее сообщение и stderr умирающего сервера доставляются.
- **Ограничение:** сама отделившаяся программа продолжает жить.

### 9. SFTP: недописанный файл остаётся на сервере
- **Ветка:** `fix/leak-sftp-partial-upload`
- **Ресурс:** файл на сервере, в том числе временный `.ffm-upload-*`.
- **Место:** `src/remote/sftp/filesystem.rs:72-79`.
- **Тесты:** `remote::sftp::filesystem::tests_fake::tests_partial::interrupted_new_upload_is_removed_from_the_server`, `new_upload_the_server_could_not_finish_is_removed_too`.
- **До:** `left: ["/work/new.txt"] right: []`.
- **Исправление:** закрыть и удалить, только если файл создан этим же вызовом (`CreateNew`). При перезаписи и занятом имени файл остаётся (отдельный тест).
- **После:** проходят.
- **Ограничение:** при обрыве связи удалить нечем, обрезок останется.

### 10. FTP: то же
- **Ветка:** `fix/leak-ftp-partial-upload`
- **Место:** `src/remote/ftp.rs:108`.
- **Тест:** `remote::ftp::tests::partial::interrupted_new_upload_is_removed_from_the_server`.
- **До:** `left: ["new.txt"] right: []`.
- **Исправление:** `DELE` после неудачной передачи в режиме `CreateNew`; при перезаписи не выполняется (отдельный тест).
- **После:** проходит. Ограничение то же, что в п. 9.

### 11. Jira: промежуточный каталог после неудачного экспорта
- **Ветка:** `fix/leak-jira-staging-dir`
- **Ресурс:** каталог `.{дата}.tmp`.
- **Место:** `src/jira/export/snapshot.rs:108-109`.
- **Сценарий:** после ошибки каталог оставался, и следующий экспорт с тем же именем отказывал.
- **Тест:** `jira::tests::export_staging::failed_snapshot_leaves_no_staging_folder` (настоящий отказ ядра из-за длины пути).
- **До:** `left behind: [".2026-11-22.tmp"]`.
- **Исправление:** удаление каталога при ошибке записи или переименования.
- **После:** проходит.

### 12. Кеш состояния git-репозиториев растёт без предела
- **Ветка:** `fix/leak-git-dirty-cache`
- **Место:** `src/git/dirty.rs:143` и `invalidate_repo_cache_for`.
- **Тест:** `git::dirty::tests_cache::visiting_many_repositories_does_not_grow_the_cache_without_limit`.
- **До:** `10000 cached repositories, at most 4096 expected`.
- **Исправление:** предел 4096, вытесняется самая старая запись.
- **После:** проходит.

### 13. Кеш статистики каталогов растёт без предела
- **Ветка:** `fix/leak-stats-cache`
- **Место:** `src/stats/cache.rs:48`.
- **Тест:** `stats::cache::tests::measuring_many_folders_does_not_grow_the_cache_without_limit`.
- **До:** `2000 cached folders, at most 256 expected`.
- **Исправление:** предел 256, вытесняется самая старая запись.
- **После:** проходит.

### 14. Клиент MCP не закрывает сеансы на сервере
- **Ветка:** `fix/leak-mcp-client-session`
- **Ресурс:** сеанс на удалённом сервере, по одному на каждый список и вызов инструмента.
- **Место:** `src/mcp_remote/session.rs:25, 54`.
- **Тест:** `mcp_remote::tests::sessions::a_finished_call_closes_the_session_it_opened`.
- **До:** последним запросом был `("POST", Some("sid-1"))` вместо `("DELETE", Some("sid-1"))`.
- **Исправление:** `DELETE` с `Mcp-Session-Id` после работы, в том числе неудачной. Ответ не важен, срок 5 с.
- **После:** проходит.
- **Изменение поведения:** один дополнительный сетевой запрос на операцию.

### 15. Клиент MCP: бесконечный список инструментов
- **Ветка:** `fix/leak-mcp-tool-pages`. Тест там называется `mcp_remote::tests::tool_pages::endless_tool_pages_are_not_collected_forever`. С веткой пункта 14 возможен текстовый конфликт в `src/mcp_remote/session.rs`.
- **Ресурс:** память и рабочий поток.
- **Место:** `src/mcp_remote/session.rs:29`.
- **Сценарий:** сервер каждый раз возвращает новый `nextCursor`.
- **Тест:** `mcp_remote::tests::sessions::endless_tool_pages_are_not_collected_forever`.
- **До:** `5000 pages collected: the test gave up`.
- **Исправление:** не более 100 страниц, затем ошибка.
- **После:** проходит.

## Проверка веток

В каждой ветке ровно два commit от `main`. «Да» означает, что проверка запускалась на этой ветке.

| №   | Ветка                            | Тест упал на первом commit | Прошёл на втором | clippy | fmt, complexity, duplication | Структура |
| --- | -------------------------------- | -------------------------- | ---------------- | ------ | ---------------------------- | --------- |
| 2   | `fix/leak-http-stalled-body`     | да                         | да               | чист   | чисто                        | прошла    |
| 3   | `fix/leak-mcp-partial-new-file`  | да                         | да               | чист   | чисто                        | прошла    |
| 5   | `fix/leak-s3-unbounded-download` | да                         | да               | чист   | чисто                        | прошла    |
| 6   | `fix/leak-shell-output-memory`   | да                         | да               | чист   | чисто                        | прошла    |
| 7   | `fix/leak-fish-grandchildren`    | да                         | да               | чист   | чисто                        | прошла    |
| 8   | `fix/leak-lsp-close-hang`        | да                         | да               | чист   | чисто                        | прошла    |
| 9   | `fix/leak-sftp-partial-upload`   | да                         | да               | чист   | чисто                        | прошла    |
| 10  | `fix/leak-ftp-partial-upload`    | да                         | да               | чист   | чисто                        | прошла    |
| 11  | `fix/leak-jira-staging-dir`      | да                         | да               | чист   | чисто                        | прошла    |
| 12  | `fix/leak-git-dirty-cache`       | да                         | да               | чист   | чисто                        | прошла    |
| 13  | `fix/leak-stats-cache`           | да                         | да               | чист   | чисто                        | прошла    |
| 14  | `fix/leak-mcp-client-session`    | да                         | да               | чист   | чисто                        | прошла    |
| 15  | `fix/leak-mcp-tool-pages`        | да                         | да               | чист   | чисто                        | прошла    |

- **Соседние тесты модулей** на втором commit проходят во всех ветках, кроме двух: в `shell-output-memory` падает 1 тест, в `lsp-close-hang` — 32. Все они из списка тестов, которым нужен `python` (см. ниже).
- **`ffm.py lint clippy`** (матрица features и архитектурные правила) прошёл на `fix/leak-lsp-close-hang` и на объединённой ветке; `lint markdown` и тест на личные данные — на объединённой ветке.
- **Сообщения commit:** у всех 26 commit подпись `G`, строк `Co-Authored-By` нет, тело сверено программой с ожидаемым текстом именно этого commit. Файлы сообщений с общими именами не использовались.
- **Переписывание сообщений:** само оно содержимое не меняло. Правки кода, внесённые тогда же и позже, перечислены здесь и в разделе о покрытии; каждая изменённая ветка проверена заново.
- **Доработано по новым правилам:** упрощены два комментария (`fsops.rs`, `fish.rs`); в `client.rs` слиты два соседних блока `impl`; тесты кешей, вывода команд и страниц MCP проверяют точный предел; добавлены тесты для `Paced` и `read_limited` и тест экспорта Jira, который работает и на Windows.
- **Возможные конфликты:** 14 и 15 между собой (`src/mcp_remote/session.rs`, `src/mcp_remote/tests.rs`); 2 с `fix/mcp-http-origin-and-timeout` (`mcp/src/http.rs`, `mcp/src/http/tests.rs`).
- **Не запускалось:** `spelling` и `coverage` (нет `typos` и `cargo-llvm-cov`), мутационная проверка, `self-test`, сборка на Linux и Windows.

### Покрытие строк

Штатная команда `ffm.py coverage` не запускалась. Вместо неё на объединённой ветке собраны тесты с `-C instrument-coverage`, запущены новые и соседние тесты, а отчёт LCOV получен через уже установленный LLVM 23. Проверены все изменённые исполняемые строки рабочего кода (266).

- **В ветках непокрытых изменённых строк на macOS нет.** Это объединённый замер, отдельно по веткам он не делался.
- **Найдено и исправлено:** четыре строки в `dirty.rs`, `stats/cache.rs`, `stop.rs` и `client.rs` не выполнялись: закрывающие скобки `if let`, у которых второй исход невозможен. Код упрощён, эти ветки проверены заново.
- **Только в объединённой ветке** не измерены `s3_download` и `read_body` в `mcp/`: их тесты в замер не входили, в ветки этот код не попал.
- **Исключений из подсчёта не добавлено.**
- **Не уверен:** Windows. Там компилируется другой вариант `Stop` (`src/lsp/process/stop.rs`, блок `cfg(not(unix))`). Его выполняют существующие тесты `lsp`, но им нужен `python`. На этой машине этот вариант собран с временной подменой `cfg`, clippy чист.

### Нестабильный тест

При замере один раз упал `an_idle_keep_alive_connection_is_closed`. Причина в самом тесте: виртуальные часы tokio не ждут событий настоящего сокета и могли сразу перейти на час вперёд. Та же ошибка была возможна в тесте ветки `http-stalled-body`. Соединение в этих тестах теперь находится в памяти; для этого `spawn_connection` принимает любой поток, как и в ветке `fix/mcp-http-origin-and-timeout`. После правки 200 запусков подряд прошли.

## Неподтверждённые (код не менялся)

1. **`run_until` в `src/ops/shell.rs`:** при ошибке `try_wait` процесс не завершается и не ожидается. Вызвать такую ошибку в тесте нечем. Предложение: завершать дерево процессов и в этой ветви.
2. **Аварийное завершение (`panic="abort"`, SIGKILL):** временные каталоги удалённого редактора и `.ffm-copy-*` могут остаться, потому что `Drop` не выполняется. Тест потребовал бы убивать собранную программу; не делал.
3. **Распаковка архива (`src/ops/archive/extract.rs`):** если распаковка оборвалась, а каталог внутри `.ffm-extract*` уже получил права без записи, удаление может не удаться. Воспроизводимого случая не построил.
4. **`mcp/src/http.rs`, `accept()?`:** любая ошибка `accept`, например нехватка дескрипторов, останавливает весь сервер. Это не утечка, а её возможное следствие. Предложение: записать ошибку и продолжить.
5. **MCP по HTTP:** число одновременных соединений не ограничено. Каждое теперь закрывается по сроку, но потолка нет; это вопрос политики.
6. **Windows, `src/complete/fish.rs`:** внуки fish после срока не завершаются. Предложение: `process_tree_job`, как у языковых серверов. На этой машине не проверить.

## Отдельная находка: тестам проекта нужна программа `python`

33 теста запускают команду `python`. На многих системах, как и на этой, есть только `python3`, и тесты падают ещё на исходном commit `06daa1c`. Ветки для этого нет: способ исправления (искать `python3`, пропускать тест или описать требование) выбирает владелец.

- `lsp::install::recipes::tests`: `custom_recipes_expand_only_the_managed_directory_and_preserve_arguments`
- `lsp::install::report::tests`: `a_cached_install_resolves_to_its_program_and_arguments`
- `lsp::install::runner::tests` (7): `excessive_installer_output_is_bounded_and_terminates_the_command`, `cancellation_and_deadlines_terminate_a_silent_installer`, `excessive_output_is_rejected_even_when_the_producer_exits_immediately`, `exit_failures_and_missing_programs_are_errors`, `installers_receive_literal_arguments_and_the_managed_directory`, `stderr_stays_out_of_the_returned_output`, `cancelling_a_running_installer_closes_its_owned_resources`
- `lsp::install::storage::tests` (2): `a_corrupt_receipt_is_reported_without_overwriting_the_installed_server`, `reusing_a_complete_install_does_not_run_its_installer_again`
- `lsp::install::tests` (3): `a_failed_installer_reports_failure_and_allows_an_explicit_retry`, `a_job_publishes_a_usable_local_command_and_preserves_server_arguments`, `dropping_a_running_install_cancels_the_process_and_removes_staging`
- `lsp::process::tests` (4): `disconnected_pipes_preserve_unsent_payloads_and_cleanup_survives_task_panics`, `observing_exit_keeps_the_process_id_reserved_until_group_cleanup`, `pipes_reject_a_child_without_connected_stdio`, `toolchain_hint_is_consumed_once_and_handles_a_panicked_stderr_task`
- `lsp::worker::lifecycle::install::tests` (4): `park_evicts_oldest_idle_server_restart_prunes_matches_and_reopen_reports_initializing`, `parking_a_fifth_server_evicts_the_oldest_idle_connection`, `rustup_missing_component_reports_install_hint_and_caches_until_restart`, `transitions::cached_installation_starts_with_the_latest_document_and_shuts_down_cleanly`
- `lsp::worker::tests` (4): `broken_shutdown_flushes_terminate_cleanly`, `edits_before_initialization_preserve_the_open_document_path`, `initialization_times_out_without_waiting_for_a_silent_process`, `pre_ready_crash_without_hint_reports_disconnected`
- `lsp::tests::worker` (6): `a_crash_during_shutdown_is_reaped_without_waiting_for_a_response`, `missing_command_and_broken_servers_report_states_without_panicking`, `registration::configuration_registration_does_not_disconnect_the_server_after_initialization`, `uncooperative_server_shutdown_is_bounded`, `unsupported_server_features_return_errors_without_stopping_the_session`, `worker_initializes_synchronizes_answers_and_shuts_down_in_order`
- `ops::shell::tests::running`: `shell_command_pauses_performance_timing_while_child_runs`

## Опровергнутые гипотезы

- Потоки чтения shell при `server &` живут, пока жив процесс: сделано намеренно и описано в коде.
- `git status` и `check-ignore`: своя группа, завершение и ожидание есть; кеш ignored ограничен 256.
- LSP: очереди, заголовки, тела и число простаивающих серверов ограничены.
- Установщик LSP, `ops/menu/process`, `git pull`, архиваторы, монтирование: общий запуск с завершением дерева, безымянные временные файлы, предел вывода.
- Headless PTY: потоки присоединяются, вывод ограничен 1 MiB, процесс завершается в `Drop`.
- Фоновые задания `*_jobs`: один рабочий поток на задание, результаты закрытых окон отбрасываются.
- Терминал: режимы восстанавливаются в `Drop`, при panic и по SIGHUP/SIGTERM.
- Локальное копирование и замена: частичные файлы удаляются.
- Удалённые соединения и базы данных: закрываются в `Drop`, у сокетов есть сроки.
- История панели ограничена 100, консоль 5000 строк, диагностика 1024 записи.
- Сеансы rmcp на нашем сервере истекают через 300 с.
- HTTP-клиенты AI, Jira и MCP: есть сроки и предел тела; страницы S3 ограничены 100.

## Запуски тестов

- **Новые тесты:** все проходят.
- **Соседние модули основной программы:** 486 прошло, 33 упало, 4 пропущено.
- **33 падения не связаны с правками:** на чистой копии исходного commit падает точно тот же набор (списки сравнены). Это тесты `lsp::` и один тест `ops::shell`; им нужна программа `python`, которой на этой машине нет (есть только `python3`).
- **Следствие:** полный цикл языкового сервера после исправления 8 здесь не проверен. Эти тесты стоит повторить там, где есть `python`.
- **`ops::packages::tests`, `ops::remote`, `s3::tests::remote_fs`:** 118 прошло.
- **`mcp/` (`http`, `fsops`, `tools::writing`, `tools::s3`):** 70 прошло.
- **Проверки структуры (длина файлов, границы модулей, unsafe):** 91 прошло.
- **clippy:** обе команды из задания без предупреждений. `cargo fmt --check` чист в обоих пакетах.

## Не запускал (и почему)

- `remote::sftp::tests_integration`, `remote::sftp::tests`: запускают `sshd`, меняют `HOME`.
- `ops::packages::tests_sudo`, `tests_interrupt`: `sudo` и сигналы.
- `s3::tests::profiles`, `complete::tests::tests_shell_args`, `jira::tests::config`: подменяют переменные окружения или работают с домашним каталогом.
- `tests/helpers_suite`, BDD и весь набор целиком: по условию задания только адресные запуски.
- Код `cfg(windows)`: не компилировался, целевой платформы нет. Там затронуты заглушка `Stop` в `src/lsp/process/stop.rs` и поле `stop` в `Process`; нужна сборка под Windows.

## Что прочитано, что нет

**Прочитано:** запуск процессов, shell, LSP, git, fish, терминал и headless, запись сеансов, все `src/application/*_jobs*`, SFTP и FTP, копирование и замена файлов, базы данных, клиент S3, экспорт Jira, HTTP-клиенты MCP и AI, архивы, wipe, `git_pull`, монтирование, кеши; в `mcp/` — HTTP, `fsops`, запись, S3, запуск.

**Прочитано частично:** `src/lsp/client.rs`, `src/ops/apply.rs`, `src/file_write.rs`, `src/kdbx.rs` и `src/keepass.rs` (без подмодулей), `src/things.rs`, `src/ops/mcp_install`, `mcp/src/tools/system.rs`.

**Не прочитано:** подмодули `src/things/`, `src/kdbx/`, `src/keepass/`, `src/ops/space_analysis`, `src/cloudflare_dns`, `src/platform/windows*`, `src/windows*`, `mcp/src/tools/{analysis,utilities,search,patterns}` и остальные инструменты MCP, интерфейс (`src/ui`) и большая часть моделей. Об утечках там ничего утверждать нельзя.

`mcp/src/automation/`: реестр сеансов не проверял по условию, прочитан только `launch.rs`.
