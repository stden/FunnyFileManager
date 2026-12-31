<!-- Purpose: State of GitHub Actions for the combined branch and what is left to fix. -->

# Состояние CI

Полный CI запускается на ветке `integration/all`:

```bash
gh workflow run tests.yml --ref integration/all
```

## Первый прогон (commit `263b93b`)

Упали шесть заданий, причины исправлены в ветках:

| Задание               | Причина                                                              | Где исправлено                                                                                              |
| --------------------- | -------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Windows Clippy        | лишний код в вариантах для Windows                                   | `fix/perf-move-sync`, `fix/mcp-s3-download-bounds`, `fix/mcp-move-no-replace`, `fix/mcp-incomplete-answers` |
| macOS, Tests, Colorer | `choose_theme`, `saved_theme`, `stat_by_listing` не названы в тестах | `feature/user-themes`, `fix/perf-ftp-stat-mlst`, `fix/perf-s3-stat-head`                                    |
| Lint                  | ширина столбцов в `image-viewer.ru.md`                               | `feature/image-protocols`                                                                                   |
| Release binary size   | `ffm-mcp` на 49 136 байт больше предела в 15 МиБ                     | `ci/mcp-binary-size`                                                                                        |

Тесты `ops::cargo_cache` дважды падали случайно: в Colorer и в macOS. Блокировка файла отпускалась только его закрытием, и её держала копия дескриптора в дочернем процессе. Исправлено в `fix/cargo-cache-lock-release`; причина выведена из кода и журналов.

## Прогон 51777090248 (commit `468e453`)

Прошли 15 заданий из 20: MCP Server, сеансы MCP на трёх системах, BDD на двух версиях Ubuntu, Windows Clippy, размер файлов, cargo-deny и мутационные проверки. Не прошли:

| Задание                      | Причина                                                                 | Состояние                                    |
| ---------------------------- | ----------------------------------------------------------------------- | -------------------------------------------- |
| macOS, Colorer               | тест в `panel_details/tests_syscalls.rs` на строку длиннее предела      | исправлено в `fix/perf-links-view`           |
| Lint                         | проверка опечаток принимала номера commit-ов в этих документах за слова | исправлено в `typos.toml`                    |
| Windows (100% Rust coverage) | тест `the_example_in_the_guide_loads` не читал окончания строк CRLF     | исправлено в `feature/user-themes`           |
| Tests & Coverage             | тесты прошли, но 15 строк не выполняются ни одним тестом                | не исправлено, список ниже                   |
| BDD (`s3`, Windows)          | не уложилось в 30 минут, как и на исходном `main`                       | решить: разделить задание или увеличить срок |

После этих исправлений запущен ещё один прогон на `integration/all`: возьмите последний из `gh run list --workflow tests.yml --branch integration/all`.

### Непокрытые строки

Проект требует покрытия 100 % строк. Каждую строку нужно выполнить тестом или упростить код так, чтобы её не стало:

- `src/config/themes/builtin/far.rs:8-10`, `src/config/themes/builtin/own.rs:7-9`: функция `rgb` вычисляется при компиляции, счётчик её не видит;
- `src/config/themes/catalog.rs:75`: ошибка чтения папки тем;
- `src/ops/menu/settings/colors.rs:54` и `:75`;
- `src/ui/image/display.rs:46`: размер ячейки по ответу терминала;
- `src/ops/file/removal/parallel/removing.rs:44`, `src/ops/file/remove_moved/sync.rs:52`: закрывающие скобки ветвей раннего выхода;
- `src/remote/ftp.rs:167`: передача ошибки дальше;
- `src/s3/remote_fs/stat.rs:49`: отказ S3 при проверке папки;
- `mcp/src/content_search.rs:136`.

## Отказы, которые были на исходном main

Подробности — в [reports/ci-baseline.md](reports/ci-baseline.md):

- покрытие в задании Colorer: 99,99 %, не выполняется строка 38 файла `src/application/system_temp_cleanup_jobs.rs`;
- в Windows падает `conpty_live_session_runs_program_pause_video_mode_typeahead_and_clean_exit`;
- два задания Windows (BDD с `s3` и сеансы MCP) не укладываются в 30 минут;
- Mutation testing при ручном запуске на `main` не находит базу для сравнения.

## Нестабильные тесты

Каждый из них падал при полном прогоне под нагрузкой и проходил отдельно:

- `application::dispatch::dialog_mouse::tests::apply::clicking_ok_runs_the_command_and_clicking_cancel_does_not`;
- `ui::disk_cleanup::tests::every_default_row_shows_the_path_it_scans`;
- тесты `ops::disk_cleanup` при параллельном запуске.

Если в `PATH` нет программы `python`, падают ещё 37 тестов, почти все — языковых серверов.
