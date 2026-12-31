<!-- Purpose: Report handed over with the review branches. -->

# Исправление находок code review: MCP-сервер FunnyFileManager

Рабочая копия: `FunnyFileManager-mcp`. Объединённая ветка — `fix/review-mcp`, по ветке на исправление — раздел «Ветки» в конце.
Разделы «Находки» и «Итоговая проверка» описывают первый этап; расхождения с ветками перечислены в разделе «Ветки».
Пути ниже даны относительно `mcp/src/`.

Порядок по каждой находке: тест на коде без исправления (падает) → исправление → тот же тест (проходит).
Для E и H перед красным прогоном сделано выделение функций без изменения поведения, иначе тест не к чему было подключить.

## Находки

### A. Сессии не освобождались, идентификаторы предсказуемы — исправлено
Код: `automation/registry.rs:22` (`IDLE_LIMIT`), `:81` (идентификатор), `:100` (`close_all`);
`automation/registry/session.rs:92` (`expire_when_idle`); `automation/connection.rs:63` (`kill`); `serving.rs:22`.

Тесты (`automation/registry/tests/lifetime.rs`), вывод до исправления:
- `an_abandoned_session_expires_and_its_child_is_waited_for` — `the abandoned session still holds its slot`
- `a_broken_transport_waits_for_its_child` — `the child was not waited for`
- `closing_every_session_waits_for_every_child` — `assertion failed: manager.sessions.lock().await.is_empty()` (на заглушке `close_all`)
- `session_identifiers_cannot_be_guessed_from_each_other` — `predictable session id: ffm-46767-1, ffm-46767-2`

Суть: сессия без запросов 15 минут закрывается, дочерний процесс дожидается (`wait`); при сбое транспорта и неудачном handshake процесс убивается и дожидается; при остановке сервера закрываются все сессии; идентификатор случайный (`ffm-{uuid}`). После исправления все четыре проходят.

Первый из этих тестов в моей первой редакции был нестабилен (7 падений из 40): при виртуальных часах ожидание настоящего процесса перематывалось. Исправлен в самом тесте; затем 60 из 60, весь набор 30 из 30, а без запуска сторожа простоя он по-прежнему падает.

Освобождение именно по закрытию MCP-соединения не делалось: в stateless-режиме экземпляр сервера живёт один запрос. Привязки сессии к клиенту нет — доступ даёт знание идентификатора.

### B. Срок запроса отсчитывался до захвата mutex — исправлено
`automation/registry/session.rs:50`. Тест `a_request_that_waited_for_the_connection_keeps_its_full_deadline`.
До: `the queued request was cut off by the first one's duration: Timeout`. Теперь у ожидания очереди и у ответа процесса отдельные сроки. Проходит.

### C. Glob — исправлено (обе части)
1. Регистр: `globmatch.rs:15` (`HOST_CASE_SENSITIVE`), `tools/patterns.rs:71,92` (параметр `case_sensitive`).
   Тесты `tests::pattern_case::a_case_sensitive_deletion_keeps_the_other_case` (до: `keep.tmp was deleted`) и
   `a_case_sensitive_name_filter_limits_replacement` (до: `left: "new" right: "old"`).
   Выбор: `glob` и `find` по-прежнему не различают регистр; изменяющие `replace` (`name_pattern`) и `delete_by_pattern`
   по умолчанию следуют ОС (Linux различает, macOS и Windows нет), параметр переопределяет.
   Фильтр `extension` у `replace` остался без учёта регистра.
2. `*` против `*` в имени: `globmatch/segment.rs:11`. Тест `globmatch::tests::a_star_in_the_pattern_is_a_wildcard_even_when_the_name_has_a_star`.
   До: `assertion failed: matches("*ax", "*x")`.

После исправления все три проходят.

### D. Молчаливо неполные ответы — исправлено
`tree_walk/gaps.rs:7`; признаки `truncated` и `skipped_errors` в `replace`, `delete_by_pattern`, `grep`, `disk_usage`,
`compare_directories`, `analyse_directory`, `find_duplicates`, `recent_files`, `largest_files`, `tree`.
`compare_directories` не называет деревья одинаковыми, если прочитаны не полностью.

Тесты:
- `tests::incomplete::unreadable_folders_are_counted_not_silently_skipped` — до: `left: Null right: 1`
- `tests::incomplete::a_grep_cut_at_the_result_limit_says_it_is_incomplete` — до: `left: Null right: true`
- `*_stopped_by_its_budget_says_so` (четыре: `replace`, `cleanup`, `tools::comparing`, `tree_walk`)

Оговорка: четыре теста на исчерпание лимита обхода опираются на новый интерфейс и **на исходном коде не запускались**.
Вместо этого проверено, что каждый падает, если отключить установку `truncated`, и проходит после восстановления.

`glob`, `find`, `search` по-прежнему обрезают ответ без признака — в находке их не было.

### E. Закладки уничтожались при ошибке чтения — исправлено
`tools/bookmarks/storage.rs:26` (`load_from`), `:79` (`create_bookmark_file`). Тесты `tools::bookmarks::storage::tests` (только временный каталог):
- `a_damaged_bookmark_file_is_not_overwritten` — до: `left: "{\n  \"new\": \"/tmp\"\n}" right: "{\"work\": \"/srv\","`
- `a_failed_first_write_leaves_no_partial_file` — до: `a truncated bookmarks file stayed behind`

Повреждённый или нечитаемый файл теперь даёт ошибку; запись атомарна. Оба проходят.
Не решено: два одновременных `set_bookmark` могут потерять одно из изменений.

### F. `view_file` зависал на FIFO — исправлено
`tools/reading.rs:73-76`, `tools/reading/open.rs`; в `Cargo.toml` добавлен `rustix` с `fs` (уже был в lock-файле).
Тест `tools::reading::tests::viewing_a_fifo_is_refused_instead_of_blocking_forever`. До: `view_file blocked on a FIFO: Timeout`. Проходит.
`head_file`, `read_lines`, `tail_file` менять не пришлось: `safe_file` принимает только обычные файлы.

### G. `grep` без ограничений — исправлено
`content_search.rs:17,19` (1000 совпадений, 2000 символов). Тесты `tests::grep_limits`:
`an_enormous_result_limit_is_capped` (до: `left: 1500 right: 1000`), `a_very_long_matching_line_is_cut` (до: `400007 bytes`). Проходят.
Часть «сотни мегабайт» опровергнута: файлы больше 10 МиБ `grep` пропускал и раньше.

### H. S3 — исправлено (все три части)
`tools/s3_transfer/download.rs:29` (запись потоком во временный файл), `:62` (`publish`); `tools/s3_transfer.rs:42` (`overwrite`);
`tools/s3_transfer/copy_source.rs:5`. Тесты `tools::s3_transfer::tests::limits`, без сети:
- `an_oversized_body_is_abandoned_as_soon_as_it_passes_the_limit` — до: `left: 100 right: 5`
- `an_existing_file_is_replaced_only_on_request` — до: `assertion failed: save_download(...).is_err()`
- `the_copy_source_is_percent_encoded` — до: `left: "bucket/dir/a b+c%?#é.txt"`

Проходят. **Изменения поведения:** `s3_download` без `overwrite=true` отказывается заменять файл;
`s3_copy` теперь принимает ключи с `?`, `#`, `%` (они кодируются). Старые тесты, ожидавшие прежнее, обновлены
(`tests_tools/tests_s3_cap.rs`, `tests_s3_mock.rs`, `tools/s3_transfer/tests/download.rs`).

### I. Перемещение — исправлено
`fsops/remove_moved.rs:60,81` (`holds`: источник удаляется, только если совпадает с копией);
`fsops/moving.rs:93` (`renameat_with` + `NOREPLACE` через `rustix`, без `unsafe`).
Тесты:
- `fsops::tests::moving::a_file_changed_after_the_copy_is_never_removed` — до: изменённый `a.txt` удалён (`NotFound`)
- `fsops::moving::tests::a_destination_that_appeared_after_the_check_survives_the_rename` — до: `the rename replaced it: Moved`

Проходят. Остаётся узкое окно между побайтовым сравнением и удалением.
На файловых системах без исключающего `rename` и на прочих ОС защищает только проверка.

### J. HTTP — частично исправлено, частично опровергнуто
- Чужой `Origin` доходил до обработчика — **подтверждено и исправлено**: `http/middleware.rs:100`, `http/cors.rs`.
  `rmcp` 3.13 проверяет `Origin`, только если список разрешённых непуст. Тест
  `http::tests::limits::a_foreign_origin_never_reaches_the_protocol_handler`, до: `left: 200 right: 403`. Проходит.
- Нет срока на чтение заголовков — **исправлено**: `http.rs:25,114` (30 с). Тест
  `a_client_that_never_finishes_its_headers_is_disconnected`, до: `the half-sent request is still held open`. Проходит.
- Нет ограничения тела запроса — **опровергнуто**: `rmcp` ограничивает его 4 МиБ
  (`DEFAULT_MAX_REQUEST_BODY_BYTES`, `tower.rs:54`). Тест `an_oversized_request_body_is_refused` проходил и до правок.
- `--token` виден в `ps`; нужен другой способ — **опровергнуто**: `FFM_MCP_AUTH_TOKEN` уже читается (`cli/parse.rs:20`).

Замечание: `--allow-origin "*"` принимает наш middleware, но `rmcp` значение `*` не понимает и ответит 403 (по чтению кода, тестом не проверялось).

### K. Корневой `.mcp.json` включал привилегированные инструменты — исправлено
Оба флага переведены в `"0"`. Тест `tests::repository_config::the_repository_mcp_config_enables_no_privileged_tools`,
до: `ffm-mcp enables FFM_MCP_ALLOW_APPLICATION for every agent`. Проходит.

### L. Hard links считались дубликатами — исправлено
`reports/duplicates.rs:46` (`distinct_files`), `:72` (`identity`: dev + inode). Тест
`reports::tests::hard_links_to_one_file_are_not_reported_as_duplicates`: файл, hard link на него, настоящая копия
и отдельная пара имён одного inode. До: `"duplicate_groups":2 … "copies":3,"paths":["original","linked","copy"] … "reclaimable":40`
при ожидаемых одной группе из двух файлов и 10 байтах. Проходит.

Имена одного inode считаются одним файлом; в группе перечисляется по одному имени на файл, остальные — в поле `hard_links`.
Группа только из hard links не выводится. Не на Unix поведение прежнее. Связи с именами за пределами обхода не учитываются:
удаление такой «копии» тоже не освободит место.

## Оставлено на решение владельца

1. **Инструменты S3 включены по умолчанию**, без отдельного разрешающего флага: `s3_upload`, `s3_delete`, `s3_copy`
   проверяют только `require_readwrite` (`tools/s3_transfer.rs`), то есть на обычном сервере агент может удалять объекты
   всеми профилями из `~/.aws`.
2. **HTTP без TLS** (`http.rs:34`): вне loopback token и данные идут открытым текстом.

Демонстрирующие тесты для этих двух пунктов не писались.

## Прочие изменения

- Разнесены файлы, превысившие 200 строк: `serving.rs`, `http/cors.rs`, `replace/report.rs`, `tools/reading/open.rs`.
- `MCP.md`: срок жизни сессий, регистр в шаблонах, неполные ответы, `overwrite`, `Origin`.

## Итоговая проверка

- `cargo fmt --check` — без замечаний.
- `cargo clippy --locked --all-targets` — без предупреждений.
- `cargo test --locked`: lib 13/13, bin 429/429 (3 пропущены, см. ниже), `bdd` 125 сценариев / 702 шага,
  `http_transport` 3/3, `application_sessions` — 9 помечены `ignore`.

**Не запускались:**
- `tools::bookmarks::tests::full_bookmark_storage_allows_updates_but_refuses_a_new_name` и
  `bookmark_storage_failures_do_not_look_like_successful_writes` — подменяют `HOME`. Их ожидания сверены с новым кодом чтением.
- `directory_tools::tests::list_drives_returns_consistent_local_entries_across_repeated_calls` — читает настоящее окружение пользователя.
- 9 тестов `application_sessions` — нужен отдельно собранный настоящий `ffm`. Изменения в жизненном цикле сессий
  с настоящим `ffm` поэтому не проверены.

**Что запускалось и о чём стоит знать:** тесты S3 обращаются только к loopback и задают `AWS_*` внутри процесса тестов;
`bdd` сам задаёт дочернему серверу временный `HOME` (код репозитория, я это не менял).
Всё проверено только на macOS; ветки кода для Linux не собирались.

## Ветки

В каждой ветке два подписанных commit (тест, затем исправление) от `main`. Push не выполнялся.

| Находка         | Ветка                               | Тест на первом commit упал | На втором прошёл | clippy `-D warnings` |
| --------------- | ----------------------------------- | -------------------------- | ---------------- | -------------------- |
| A, B            | `fix/mcp-session-lifecycle`         | да                         | да               | да                   |
| C (звёздочка)   | `fix/mcp-glob-literal-star`         | да                         | да               | да                   |
| C (регистр)     | `fix/mcp-glob-delete-case`          | да                         | да               | да                   |
| D               | `fix/mcp-incomplete-answers`        | да                         | да               | да                   |
| E               | `fix/mcp-bookmarks-data-loss`       | да                         | да               | да                   |
| F               | `fix/mcp-view-file-fifo`            | да                         | да               | да                   |
| G               | `fix/mcp-grep-output-limits`        | да                         | да               | да                   |
| H (копирование) | `fix/mcp-s3-copy-source-encoding`   | да                         | да               | да                   |
| H (загрузка)    | `fix/mcp-s3-download-bounds`        | да                         | да               | да                   |
| I (сверка)      | `fix/mcp-move-verify-before-remove` | да                         | да               | да                   |
| I (замена)      | `fix/mcp-move-no-replace`           | да                         | да               | да                   |
| J               | `fix/mcp-http-origin-and-timeout`   | да                         | да               | да                   |
| K               | `fix/mcp-repo-config-safe-defaults` | да                         | да               | да                   |
| L               | `fix/mcp-duplicates-hard-links`     | да                         | да               | да                   |

Для D: на первом commit падают два теста из восьми выбранных `test_command` (нечитаемый каталог и предел `grep`);
тесты на предел обхода проходят уже на первом commit, потому что признак выставляется кодом, который нужен им для сборки.

Проверки на каждой ветке: `ffm.py lint fmt`, `complexity`, `duplication`, `architecture`, `markdown` (где менялись `.md`),
`cargo clippy --locked --all-targets -- -D warnings` в `mcp/`, все тесты `mcp` (кроме трёх перечисленных выше).
Полный `ffm.py lint clippy` и тест на личные данные — на объединённой ветке (корневой код в ветках не менялся).
Не запускались: `typos` и `coverage.py` (инструментов нет), Linux и Windows, `ffm.py lint self-test`.

Покрытие изменённых строк измерено на macOS через `llvm-cov` (не `coverage.py`). Не выполнены локально только
`mcp/src/tools/bookmarks.rs:57-60` и `mcp/src/tools/bookmarks/storage.rs:58-61`: их выполняют два теста, подменяющие `HOME`.
Покрытие на Linux и Windows — по рассуждению; менее всего уверен в ветках кода под `cfg`
(`fsops/moving.rs`, `tools/reading/open.rs`) и в тесте со ссылками на Windows (`symlink_file` требует права на создание ссылок).

Изменения по сравнению с первым этапом:
- список `FILESYSTEM_MODULES` в `tests/module_boundaries/mcp/filesystem.rs` (файл вне `mcp/`) дополнен новыми модулями,
  иначе архитектурный тест проекта не проходит; длина массива меняется, поэтому четыре ветки конфликтуют в этой строке;
- `serving.rs` не принимает `FfmServer` по имени (правило проекта для функций инструментов); на `run_server` добавлен `#[expect]`;
- сторож простоя сессии упрощён: ветка «запрос ещё выполняется» была недостижима и удалена;
- обход собирает записи одного каталога в список перед обработкой (`Gaps::listed`): память растёт с размером каталога;
- из J убраны тест ограничения тела запроса (проходил без правок) и вынос `http/cors.rs`;
- добавлены тесты на ветви ошибок ради покрытия; переименован тест `unknown_lengths_are_checked_after_the_body_is_collected`.

Тела commit — на русском и английском, без `Co-Authored-By`; все 29 commit проверены: подпись `G`, 28 тел в ветках
совпали с задуманными для своего commit. Описания pull request: `pr-descriptions/fix-mcp-*.md`; перечень веток: `mcp-branches.json`.
Русские версии `MCP.md` не создавались: в нём сделаны точечные правки.
