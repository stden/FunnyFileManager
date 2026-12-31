<!-- Purpose: Report handed over with the review branches. -->

# Страница репозитория FunnyFileManager, ветка `docs/project-page`

## Что сделано

- `README.md` перестроен, добавлен `README.ru.md`. Подробности перенесены в `docs/user-guide{,.ru}.md` (возможности, клавиши, редактор, командная строка, WSL) и в `CONTRIBUTING{,.ru}.md` (сборка, проверки, покрытие, архитектура, ссылки на тесты и измерения).
- Снимки получаются одной командой `sh scripts/screenshots.sh`; workflow `.github/workflows/screenshots.yml` на pull request сравнивает их побайтово и выкладывает свежие как artifact.
- `CHANGELOG{,.ru}.md`, `SECURITY{,.ru}.md`, две формы issue (двуязычные подписи в одной форме), шаблон pull request.
- `scripts/check_translations.sh` и шаг в `lint.yml`.
- Описание pull request: `pr-descriptions/docs-project-page.md`.
- `cliff.toml` не добавлен: git-cliff на машине нет, проверить config нечем.
- `LICENSE` и `CODE_OF_CONDUCT` не добавлены.

## Находки по ходу работы

- Закоммиченные раньше `editor-dotenv-selection.svg` и `wsl-manager.svg` отстали от программы (другие цвета и начертание). Они получены заново.
- Пример `wsl_snapshot` вне Windows выводил в приглашении ветку checkout: `C:\Projects` там относительный путь. Исправлено переходом во временный каталог.
- `docs/screenshots/editor-dotenv-selection.png` удалён: на него больше никто не ссылается, и получить его сценарием нельзя.
- `.mcp.json` репозитория включает `FFM_MCP_ALLOW_KDBX` и `FFM_MCP_ALLOW_APPLICATION`; README об этом предупреждает.
- В прежнем README не говорилось, что S3 требует `--features s3`.

## Цифры в README

| Цифра                                       | Источник                                                                                                            | Условия                                                                                  |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Покрытие 100 % в Linux и Windows            | `.github/workflows/tests.yml`, jobs `coverage` и `windows`                                                          | требование CI, а не измеренное мной значение                                             |
| 9 521 тестовая функция, из них 440 в `mcp/` | `git grep -E '^\s*#\[(tokio::)?test(\(\|\])' -- '*.rs' \| wc -l` (для `mcp/` — pathspec `'mcp/*.rs' 'mcp/**/*.rs'`) | все платформы и features; не число тестов одного запуска                                 |
| Пределы 25 MiB и 15 MiB                     | job `size` в `tests.yml`                                                                                            | Linux, release; сами размеры не измерялись                                               |
| Контраст не меньше 4,5:1                    | `docs/ui-quality.md`                                                                                                | экраны из набора fixtures; тест сейчас не запускался                                     |
| Поиск 2,368 мс (было 52,883 мс)             | `docs/content-search-performance.md`                                                                                | ASCII около 8 MiB, без совпадений, тёплый cache, Rust 1.98.1, Criterion mean, 20 выборок |
| 0,628 / 1,02 / 2,11 мс (график)             | `docs/editor-performance.md`                                                                                        | Windows, Rust 1.98.1, 2026-09-07, 120×40, без вывода в терминал                          |
| 63 инструмента MCP                          | `grep '#\[tool(' mcp/src`, `mcp/MCP.md`                                                                             | ветка от `main`                                                                          |
| Rust 1.100.1                                | `rust-toolchain.toml`, `Cargo.toml`                                                                                 |                                                                                          |

Время запуска и размер исполняемого файла не указаны: измерений нет. Оговорка про измерения редактора: после 2026-09-07 cache подсветки менялся (см. конец того же документа), стоит перемерить на спокойной машине.

## Снимки

Команда: `sh scripts/screenshots.sh [каталог]` (внутри — `cargo run --no-default-features --example …`).

| Файл                                               | Пример                     | Что на нём                     |
| -------------------------------------------------- | -------------------------- | ------------------------------ |
| `panels.svg`, `viewer.svg`, `menu.svg`, `copy.svg` | `readme_snapshots` (новый) | две панели, F3, F9 → Files, F5 |
| `editor-dotenv-selection.svg`                      | `editor_snapshot`          | редактор с выделением          |
| `wsl-manager.svg`                                  | `wsl_snapshot`             | менеджер WSL (в руководстве)   |

Состояния экрана заданы кодом примеров (как в прежних двух), а не нажатиями клавиш в запущенной программе; рисует их настоящий `ui::ui`. Набор fixtures теста `ui::tests::quality` для README не использовался: имена в нём проверочные (`selected.txt`, `marked.txt`). Сам тест не запускался.

Единственное вмешательство в кадр: показания часов заменяются на `12:00 PM` до выгрузки (`examples/support/clock.rs`). SVG руками не правились. В них только `svg`, `title`, `g`, `rect`, `text`: нет сценариев, стилей, ссылок и внешних ресурсов. Шрифт — `Consolas, DejaVu Sans Mono, monospace`, то есть берётся с машины читателя.

## Что проверено

| Проверка                                                                                          | Итог                                                                       |
| ------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `sh scripts/screenshots.sh` дважды, второй раз с другими `HOME`, `USER`, `LOGNAME`, `TZ`          | файлы совпали побайтово (только macOS)                                     |
| Просмотр всех шести SVG после растеризации `qlmanage`                                             | содержимое верное; миниатюра обрезает правый край, это свойство `qlmanage` |
| `cargo clippy --no-default-features --example` для трёх примеров, `-D warnings`                   | прошло                                                                     |
| `ffm.py lint fmt`, `complexity`, `markdown`                                                       | прошли (после commit-ов код не менялся)                                    |
| `actionlint`, `shellcheck -S warning scripts/*.sh`                                                | прошли                                                                     |
| Формы issue и workflows читаются как YAML (`ruby -ryaml`)                                         | прошли                                                                     |
| `check_translations.sh` на исправной и на испорченной копии                                       | код 0 и код 1 с тремя верными сообщениями                                  |
| Относительные ссылки и якоря в двуязычных документах (разовый сценарий)                           | все ведут к целям                                                          |
| Поиск по изменённым текстовым файлам адресов, домашних путей, IP и ключей (свой regex, до commit) | совпадений нет                                                             |
| Подписи                                                                                           | пять commit-ов, везде `G`; строк `Co-Authored-By` нет                      |

## Что не проверено

- Отображение на GitHub (см. ниже), сами workflows, GitHub-проверка форм issue.
- Совпадение снимков в Linux с полученными в macOS. По коду различий для этих экранов нет (`cfg` в интерфейсе касаются Windows), но Linux не запускался. Если байты разойдутся, свежие файлы будут в artifact `screenshots`.
- `Cargo.lock` приложения не отслеживается, поэтому новая версия `ratatui` может изменить снимки и уронить проверку без изменения кода.
- `typos`, `yamllint`, `ruff`, `mypy` локально отсутствуют; Python в ветке не менялся.
- Тест `private_data_lint_test`, `cargo test`, покрытие, `lint duplication` и полный `lint clippy` не запускались. Рабочий код в `src/` не менялся; `examples/` из покрытия и проверки дублирования исключены.
- Команды установки из README не выполнялись. Требование OpenSSL выведено из зависимости `libssh2-sys` → `openssl-sys` в `Cargo.lock`, требование mold — из `.cargo/config.toml`.

`target/` этой рабочей копии после проверки удалён (`cargo clean`, 2,1 ГБ).

## Commit-ы

```text
30dd5cc [+] Check that translated documents keep pace
0f6feb6 [!] Rebuild README around screenshots and facts
04154db [+] Add contributor guide, policy and templates
6cecfc7 [+] Add a changelog in English and Russian
dbe9dd8 [+] Render README screenshots with one command
```

## Что дополнить после объединения веток

| Ветка                               | Где                                               | Что                                                                                 |
| ----------------------------------- | ------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `feature/user-themes`               | README «What it does», руководство                | темы, файлы тем, `NO_COLOR`; при желании снимок тем; перезапустить `screenshots.sh` |
| `feature/image-protocols`           | README «What it does» и «Limitations» (оба языка) | GIF, WebP, BMP вместо «PNG and JPEG»; kitty и sixel                                 |
| `fix/mcp-repo-config-safe-defaults` | README «MCP server» (оба языка)                   | убрать абзац о том, что `.mcp.json` включает kdbx и application                     |
| остальные `fix/*`                   | цифры, `CHANGELOG`                                | число тестов и инструментов пересчитать; перечислить исправления в `Unreleased`     |
| `ci/release`                        | README «Install» и «Limitations», badges          | готовые сборки и ссылка на Releases вместо «no prebuilt binaries»                   |
| любая, меняющая интерфейс           | `docs/screenshots`                                | `sh scripts/screenshots.sh`                                                         |

Согласование с `ci/release`: на момент работы в ней не было ни `release.yml`, ни `docs/RELEASING.md`. Чтобы workflow мог взять заметки к версии, оба changelog держат заголовки `## [Unreleased]` и `## [X.Y.Z] - ГГГГ-ММ-ДД`; текст версии — от её заголовка до следующего `## [`. Перед tag раздел `Unreleased` переименовывается в обоих файлах. У `0.1.0` даты нет.

## Решения владельца

- `LICENSE`: в `Cargo.toml` указано MIT, файла нет; текст с именем правообладателя — за автором.
- Включить Private vulnerability reporting (Settings → Security), иначе кнопки из `SECURITY.md` не будет.
- Включить Issues в fork, если формы нужны там; labels `bug` и `enhancement` должны существовать.
- Описание репозитория, например: «Dual-panel terminal file manager in Rust with an MCP server». Topics: `file-manager`, `tui`, `terminal`, `rust`, `mcp`, `far-manager`.
- Social preview 1280×640: не делался.
- Discussions: ничего в ветке на них не ссылается.

## Что нужно посмотреть глазами на GitHub

| Файл                                                | На что смотреть                                                                                                                                                                |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `README.md`, `README.ru.md`                         | отображаются ли badges CI и Lint: адреса `../../actions/...` без имени владельца, на GitHub не проверены (в fork badge покажет состояние только после первого запуска Actions) |
| они же                                              | диаграмма `xychart-beta`: рисуется ли, читаются ли подписи по оси и кириллица                                                                                                  |
| они же                                              | ссылки-якоря под badges; таблица 2×2 со снимками: читается ли текст на уменьшенных изображениях и на телефоне                                                                  |
| `docs/screenshots/*.svg`                            | тонкие швы между ячейками (видны при растеризации `qlmanage`), разрывы в двойных рамках, ширина знаков в Safari, Chrome и Windows                                              |
| `docs/user-guide{,.ru}.md`                          | снимки редактора и WSL, клавиша `Ctrl+\` в таблице                                                                                                                             |
| `CONTRIBUTING{,.ru}.md`                             | диаграмма `flowchart`                                                                                                                                                          |
| `.github/ISSUE_TEMPLATE/*.yml`, шаблон pull request | формы открываются и выглядят понятно                                                                                                                                           |
