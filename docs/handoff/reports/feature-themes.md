<!-- Purpose: Report handed over with the review branches. -->

# Цветовые темы, ветка `feature/user-themes`

## Что сделано

- Options → Colors открывает список: `blue`, `black`, `gray` (как раньше), встроенные темы `dos-navigator`, `norton-commander`, `volkov-commander`, `midnight-commander`, `light`, `high-contrast` и темы пользователя. Far Manager — это прежние `blue`/`black`/`gray`. Выбор действует сразу.
- Темы из файлов `themes/*.yaml` и `*.yml` рядом с `settings.yaml`. 48 слотов, незаданные берутся из основы. Ошибка называет файл и поле. Не больше 16 КиБ на файл и 64 файлов. Файл может задать только цвета.
- Выбор сохраняется новым ключом `theme`; прежний ключ `colors.theme` и страница `Colors` читаются как раньше.
- При `NO_COLOR` курсор и выбранные строки выводятся инверсией, отметки и поля ввода подчёркиванием.
- Без `COLORTERM=truecolor|24bit` значения `#rrggbb` заменяются ближайшими из 256.
- Документация: `docs/themes.md`, `docs/themes.ru.md`, строка в `README.md`. Пример файла темы — в документации (в `examples/` только примеры на Rust); тест проверяет, что он разбирается.

## Совместимость с изображениями kitty

- Приведение `#rrggbb` к 256 цветам происходит при построении палитры (`models::Settings::palette()`), ячейки экрана оно не затрагивает. Конфликта нет.
- Перекраска темой и обработка `NO_COLOR` — это проходы по отрисованному буферу (`src/ui/theme/recolor.rs`). Оба теперь пропускают ячейки, начинающиеся с U+10EEEE. Тест `a_kitty_placeholder_keeps_the_image_id_in_its_colour` до исправления не проходил.
- При `NO_COLOR` crossterm сам не передаёт цвета, поэтому идентификатор картинки до терминала не дойдёт. Это должна учесть ветка изображений (например, не показывать картинки при `NO_COLOR`).
- Тень диалога (`render_shadow`) существовала раньше и меняет цвета ячеек под собой. Ветке изображений стоит проверить картинку под диалогом.

## Насколько схемы похожи на оригиналы

Схемы составлены из 16 цветов ANSI; это не точные копии, оттенки задаёт палитра терминала. Кроме части `dos-navigator`, они составлены по памяти.

`dos-navigator` исправлен по снимку экрана DOS Navigator 1.51 из английской Wikipedia (`DOS_Navigator.png`). Снимок сверял координирующий агент и передал значения; сам я изображение не открывал.

- Сверено: фон и рамка панели, заголовки столбцов, файлы, каталоги, программы, курсор, путь активной панели, строка сведений, строка меню, строка клавиш.
- Не сверено: открытое меню и его выбранная строка, диалоги, поля ввода, кнопки, диалог ошибки, отметки, скрытые и пропускаемые Git элементы.
- Расхождения: размеры, даты и итоги тоже жёлтые (общий слот с заголовками); в выпадающих меню горячие буквы жёлтые; дерево каталогов ярко-голубое; отдельного цвета архивов нет; командную строку тема не окрашивает.

Для строки клавиш и строки сведений добавлены слоты `keybar_bg`, `keybar_fg`, `panel_info`; в остальных темах они равны прежним цветам. В пользовательской теме `cursor_bg` больше не меняет подписи клавиш.

| Тема                                    | Уверенность                                                                                 | Что сравнить со снимками экрана                                |
| --------------------------------------- | ------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `norton-commander`                      | высокая: фон, файлы, курсор, отметки, строка клавиш; средняя: меню, диалоги, диалоги ошибок | серые диалоги, меню, скрытые файлы                             |
| `volkov-commander`                      | средняя: цвета совпадают с `norton-commander`, отличий оригинала я не помню                 | все элементы, прежде всего меню и диалоги                      |
| `midnight-commander` (стандартный skin) | высокая: фон, файлы, курсор, отметки; средняя: меню, диалоги, ошибки                        | меню и его выбранная строка, заголовки столбцов, строка клавиш |
| `dos-navigator`                         | сверенные по снимку части — высокая; остальное низкая или средняя                           | открытое меню, диалоги, поля, кнопки, отметки                  |
| `light`, `high-contrast`                | собственные схемы, сравнивать не с чем                                                      | читаемость                                                     |

Окраска меняет только цвета: рамки, расположение и вид диалогов остаются как в FFM.

## Что не сделано

- Solarized, Gruvbox, Nord: после уточнения про классические менеджеры не добавлялись.
- Типизированное поле `colors.theme` интерфейс не читает; так было до этой ветки, я это не менял.
- Тест встроенных тем требует только, чтобы цвет текста отличался от фона; коэффициент контраста не считается, в проверку `docs/ui-quality.md` новые темы не включены.

## Изменения в существующем коде и тестах

- Значения сдвинуты на единицу в одной составляющей, чтобы слоты различались: `FILE`, `DATA`, `KEYBAR_BG` (новая константа), `FIELD_BG`, `DIALOG_FOCUS_BG`, `WARNING_FOCUS_BG`, `CODE_KEYWORD`, `CODE_STRING`. В `palette/hotkey.rs` и `palette/disabled.rs` новые значения добавлены в списки фонов.
- Изменены существующие тесты: `ui/tests/overlay_controls.rs`, `ui/tests/overlay_confirm.rs` (числа заменены константами), `models/settings/tests.rs`, `ops/menu/settings/tests/{saving,loading_files}.rs` (новое поле `theme`), `application/tests/bdd/{editor,panel_badges}.rs`, `tests/helpers_suite/{highlight_render_test,editor_workflow_test}.rs` (новые значения цветов), `ui/tests/panel_rendering.rs` и `ui/lsp_editor/tests_layout.rs` (константа `KEYBAR_BG`).

## Проверки

| Проверка                                                                     | Результат                             |
| ---------------------------------------------------------------------------- | ------------------------------------- |
| `python3 ffm.py lint fmt`, `complexity`, `duplication`, `markdown`, `clippy` | пройдены                              |
| `cargo clippy --all-targets --features test-helpers,s3`                      | пройдена                              |
| `cargo test --features test-helpers --lib`                                   | 7760 пройдено, 2 отказа, 12 пропущено |
| `--lib -- ops::cargo_cache ops::disk_cleanup --test-threads=1`               | 72 пройдено                           |
| `--test helpers_suite -- highlight editor_workflow wsl_workflow`             | 22 пройдено                           |
| `--test integration_suite -- private_data ui_tests`                          | 47 пройдено                           |

Полный прогон библиотеки запускался с каталогом в `PATH`, где `python` указывает на `python3`: без этого тесты LSP и установки серверов не находят программу `python` на этой машине. Отказы полного прогона — в тестах `ops::cargo_cache` и `ops::disk_cleanup`, каждый раз в разных; этот код ветка не меняет, при запуске в один поток все проходят. Причину отказов я не выяснял.

Остальные наборы из `tests/` (`bdd`, `bdd_ru`, `tui_bdd`, прочие части `helpers_suite` и `integration_suite`) локально не запускались. Не запускались `typos`, `ruff`, `mypy`, `yamllint` и измерение покрытия: этих программ здесь нет.

Все commit-ы подписаны (`%G?` = `G` у каждого), строк `Co-Authored-By` — 0.

## Покрытие

Измерить локально нечем (`cargo-llvm-cov` не установлен). По чтению кода новые строки выполняются тестами. Не подтверждено:

- `src/ops/menu/settings.rs`, строка `Display::detect` в `load_default`: выполняется, только если тесты запуска (`bootstrap`) проходят через `load_default`.
- `src/config/themes/catalog.rs`, ветка ошибки `read_dir`: на Windows тест `a_folder_that_cannot_be_listed_is_reported` рассчитывает на код ошибки, отличный от `NotFound`; это не проверено.

Новых исключений из покрытия нет.

## Не проверено глазами в настоящем терминале

Проверялось только тестами, на буфере ratatui и на выводе crossterm. Причина невидимости курсора при `NO_COLOR` подтверждена выводом crossterm: `ESC[1m ESC[;m` — атрибут отменяется сразу после включения. Для проверки вручную (`cargo run`):

1. F9 → Options → Colors, пройти все темы: панели, курсор на обычном и отмеченном файле (Insert), F9 (меню), F5 и F8 (диалоги и ошибки), F1, F3 и F4 на исходном файле.
2. Сравнить `dos-navigator`, `norton-commander`, `volkov-commander`, `midnight-commander` со снимками экрана оригиналов по таблице выше.
3. `NO_COLOR=1 cargo run`: виден ли курсор в панели, меню и диалоге, различимы ли отметки.
4. `env -u COLORTERM cargo run` с темой из файла с `#rrggbb`: цвета близки к заданным. Внутри tmux `COLORTERM=truecolor` задаёт сам tmux, это не говорит о внешнем терминале.
5. Положить в `~/.config/ffm/themes/` пример из `docs/themes.ru.md`, затем испортить в нём цвет и проверить сообщение в строке состояния.

## Пример файла темы

```yaml
name: ocean
base: midnight-commander
colors:
  panel_bg: "#002b36"
  panel_file: "#93a1a1"
  cursor_bg: 24
  cursor_fg: white
  panel_marked: light-yellow
```

## Commit-ы

```text
dc10d81 [!] Theme the key bar and information row apart
cca0079 [+] Test key bar and info row theme slots
6e35584 [!] Match Dos Navigator to its screenshot
63ac24f [+] Pin the Dos Navigator screenshot colours
30373ff [!] Expect the shifted colours in tests
c90ffad [!] Keep theme code within the lint limits
0336ea7 [+] Document colour themes
3b9985c [!] Keep kitty image ids out of recolouring
310eb64 [+] Test every interface colour under a theme
6fefc08 [!] List only changed slots in theme variants
7c83b79 [+] Draw themes and keep NO_COLOR legible
9527ad3 [+] Add theme and NO_COLOR screen tests
da16b07 [+] Choose a theme in the Colors list
c3ba802 [+] Add theme selection and saving tests
5e3ae13 [+] Load user themes from YAML files
06af2b9 [+] Add theme file and folder tests
4bede14 [+] Add built-in colour themes
8ef341b [+] Parse theme colour values
933a887 [+] Add built-in theme contrast tests
7741f40 [+] Add theme colour value tests
```
