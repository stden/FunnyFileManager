<!-- Purpose: Report handed over with the review branches. -->

# Исправления по review производительности FunnyFileManager

Дата: 2026-12-25. Рабочая копия `FunnyFileManager-perf`, объединённая ветка `fix/perf`. Всё проверено на macOS (Apple Silicon); Linux и Windows локально не собирались. Push не выполнялся.

Тесты запускались командой `cargo test --features test-helpers,s3 --lib <фильтр>` из корня рабочей копии.

## Итог по находкам

| Находка                                     | Статус       | Ветка                    |
| ------------------------------------------- | ------------ | ------------------------ |
| P1. Копирование вне Linux порциями по 8 КиБ | исправлено   | `fix/perf-copy-buffer`   |
| P2. Список S3 обрывается после 100 страниц  | исправлено   | `fix/perf-s3-page-limit` |
| P3. `stat` перечисляет родителя (FTP)       | исправлено   | `fix/perf-ftp-stat-mlst` |
| P3. `stat` перечисляет родителя (S3)        | исправлено   | `fix/perf-s3-stat-head`  |
| P4. «Ссылки» опрашивают файлы заново        | исправлено   | `fix/perf-links-view`    |
| P4. «Владельцы» опрашивают файлы заново     | опровергнуто | —                        |
| P5. Жёсткие ссылки в размере каталога       | исправлено   | `fix/perf-hardlink-size` |
| P6. Перемещение без `sync` копии            | исправлено   | `fix/perf-move-sync`     |

У каждой ветки два подписанных commit: тест (падает) и исправление (проходит).

## P1

- Место: `src/utils/copy_file.rs` (`copy_in_chunks`), новый `src/utils/copy_file/buffered.rs`.
- Тест: `a_big_file_is_written_in_buffer_sized_pieces`.
- До: `first write: Some(8192)` (1153 записи на файл 9 МиБ).
- Исправление: свой цикл с одним буфером 8 КиБ – 1 МиБ; сообщения о ходе по-прежнему через 4 МиБ. Путь Linux не изменён.
- После: проходит. Скорость я заново не измерял; цифры review (1548 против 4078 МиБ/с) в тексты commit и pull request не включены.

## P2

- Место: `src/s3/pages.rs` (`collect_pages`).
- Тест: `a_listing_cut_off_by_the_page_limit_is_an_error`.
- До: `an incomplete listing was returned as complete: 100`.
- Исправление: ошибка `S3 listing is incomplete: more than 100 pages`.
- После: проходит. Прежняя проверка в `src/s3/tests/list_objects.rs`, закреплявшая обрыв, изменена.
- Решение за владельцем: каталог с более чем 100 000 записей теперь не открывается (раньше показывался частично). Пустой или повторяющийся continuation token по-прежнему молча заканчивает список. Текст ошибки `RemoteError::from(io::Error)` заменяет общим «remote file transfer failed», так что в панели причина не названа.

## P3, FTP

- Место: `src/remote/ftp.rs`, новый `src/remote/ftp/stat.rs`, `stat_by_listing` в `src/remote/filesystem.rs`.
- Тест: `uploading_new_files_does_not_list_the_destination_folder` (тестовый FTP-сервер на loopback).
- До: `left: 6  right: 0` (число `MLSD`/`LIST`).
- Исправление: `MLST`; обычный файл и ответ 550 принимаются сразу, каталог, ссылка и сервер без `MLST` проверяются по списку родителя.
- После: проходит.
- Риски: ответ 550 из-за прав считается отсутствием имени, и загрузка `CreateNew` продолжится; ссылка на файл, которую сервер описывает как файл, будет считаться файлом. На настоящих FTP-серверах не проверялось.

## P3, S3

- Место: `src/s3/remote_fs.rs`, новый `src/s3/remote_fs/stat.rs`, `head_object` в `src/s3/remote_fs/ops.rs`.
- Тест: `a_file_is_asked_about_by_its_own_key` (`StaticReplayClient`, без сети).
- До: `the parent was listed: ["GET .../b/?list-type=2&delimiter=%2F&prefix=dir%2F"]`.
- Исправление: `ListObjectsV2` с `prefix=ключ/` и `max-keys=1`, затем `HeadObject`. Порядок сохраняет прежнее преимущество каталога над одноимённым объектом: иначе удаление каталога досталось бы объекту.
- После: проходит.

## P4

- Место: `src/ops/panel_details.rs`.
- Тест: `the_links_view_does_not_query_rows_the_listing_already_answered`.
- До: `queried: [None, Some("folder"), Some("first"), Some("link"), Some("second")]`.
- Исправление: в Unix число ссылок берётся из `DirEntry::links`, для символической ссылки выполняется только `read_link`; `..` по-прежнему запрашивается.
- После: проходит.
- «Владельцы» опровергнуты: колонка показывает `user:group`, а в `DirEntry` есть только имя пользователя (`src/directory.rs`, `owner: self.owners.of(attributes)`); идентификатора группы в строке нет, повторный запрос нужен.

## P5

- Место: `src/stats/budget.rs`, `measure.rs`, `walk.rs`, `walk/tally.rs`.
- Тест: `a_hard_linked_file_is_sized_once`.
- До: `left: 907  right: 307`.
- Исправление: в Unix размер достаётся первому встреченному имени, как в `du` и в `stats/allocated.rs`; имена по-прежнему считаются файлами. Windows не изменён.
- После: проходит.

## P6

- Место: `src/ops/file/remove_moved.rs`, новые `remove_moved/sync.rs` и `witness.rs`. Все пути перемещения (`placement.rs`, `replace.rs`, `transfer.rs`) идут через `remove_moved`.
- Тест: `every_copied_file_and_folder_is_synced_before_anything_is_removed`.
- До: `.../copy/a was not synced before the removal: [Removing(".../source/inner/b"), ...]`.
- Исправление: `fsync` каждой скопированной записи и один `sync_all` каталога назначения до первого удаления; при ошибке источник остаётся. Файловые системы без `fsync` и нечитаемые копии пропускаются. В Windows сброс не выполняется.
- После: проходит.
- Замедление перемещения не измерялось. Отключение питания не моделировалось: доказан только порядок вызовов.

## Проверки

### Проверки веток

Для каждой из семи веток: `ffm.py lint fmt`, `complexity`, `duplication`; `cargo clippy --all-targets -- -D warnings` в трёх наборах (default, `--all-features`, `--no-default-features --features test-helpers`); `module_boundaries_test`, `unsafe_boundary_test`, `file_line_limit_test`. На втором commit прошли доказывающий тест и тесты соседних модулей.

Все проверки успешны. Единственный сбой был на `fix/perf-s3-stat-head`: без feature `s3` реэкспорт `stat_by_listing` не использовался. Второй commit переписан (`#[cfg(feature = "s3")]`), после чего повторены `fmt`, три набора clippy и тест `s3::tests::stat::`; архитектурные тесты и тесты соседних модулей после этой однострочной правки не повторялись.

При слиянии `fix/perf-s3-stat-head` с `fix/perf-ftp-stat-mlst` возможен конфликт в `src/remote.rs`: нужен реэкспорт без `cfg`.

Тест на личные данные запускался на `fix/perf`, по веткам отдельно не повторялся.

Локально не запускались: `typos`, покрытие (`cargo-llvm-cov`), ruff, mypy, yamllint, `ffm.py lint self-test` целиком. Из self-test отдельно прошли `test_readability.py` и `test_recording.py`. Markdown, Python, shell и workflow не менялись.

Полный `ffm.py lint clippy` выполнен на `fix/perf`; единственное замечание (`server.rs`, 202 строки) устранено, после чего повторены clippy и архитектурные тесты. Для отдельных веток clippy в `mcp/` и `colorer-sys/` не запускался.

### Тесты

Запускались фильтры `copy_file::`, `s3::`, `remote::ftp`, `remote::tests`, `ops::remote::`, `ops::file::`, `ops::tests::copy_move`, `panel_details`, `stats::`, `remove_moved`, `space_analysis`, `dir_size` (все с `--skip sftp`), `module_boundaries_test`, `unsafe_boundary_test`, `file_line_limit_test`, `integration_suite private_data` (9 тестов). Среди тестов `s3::` есть существующие, которые на время выполнения сами переносят `HOME` во временный каталог.

Не запускались: весь набор целиком, `tui_bdd`, BDD, тесты `mcp/`, benches. `remote::sftp` исключён: тест `real_ssh2_session_rejects_unconnected_password_agent_and_short_known_hosts` завис при широком фильтре `remote::` (код SFTP я не менял); свой процесс теста я остановил.

### Покрытие (рассуждением, не измерено)

- Для новых ветвей добавлены тесты: ошибка и прерывание чтения, отказ и корень для `MLST`, бакет в S3, строка без признака ссылки, пропуски и отказы сброса на диск.
- `src/ops/file/remove_moved/sync.rs`, ветвь `PermissionDenied` в `flush`: не выполнится, если тесты идут от root.
- `src/ops/file/remove_moved/sync.rs`, не-Unix вариант `sync_copy`, и `src/stats/walk.rs`, не-Unix вариант `record`: проверены только на типы временной подменой `cfg`.
- Исключения из покрытия не добавлялись.

## Что убрано при самопроверке

Обёртка `note` в `sync.rs`, дубль сборки клиента S3 в тесте, ссылки «as before» и на прежнее поведение в комментариях, недостижимый в Windows код закрыт `cfg(unix)`.

## Предложения без исправления (решение за владельцем)

- Клонирование крупных файлов (`fclonefileat`, `FICLONE`) с порогом по размеру.
- Sparse-путь на сжатых файлах.
- Тяжёлая работа в потоке интерфейса: Quick View, индекс строк просмотрщика, поиск.
- Перечитывание обеих панелей после каждой операции и отсутствие слежения за файловой системой.
- Опрос цикла событий раз в 100 мс.
- Запуск `powershell.exe` при чтении каталога в Windows.
- Проверки git на сетевых файловых системах.

## Замечание о commit

Строка `Co-Authored-By` убрана из всех commit моих веток, тела двуязычные. Первый вариант двух commit на `fix/perf` имел эту строку; они переписаны.
