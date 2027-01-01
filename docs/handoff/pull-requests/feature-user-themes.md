<!-- Purpose: Pull request description, English and Russian. -->

# Add colour themes and keep the cursor visible with NO_COLOR

## English

**Added.** Options → Colors opens a list: `blue`, `black`, `gray` as before, the
built-in themes `dos-navigator`, `norton-commander`, `volkov-commander`,
`midnight-commander`, `light`, `high-contrast`, and themes read from
`themes/*.yaml` beside `settings.yaml`. A theme file sets colours only, is at most
16 KiB, and at most 64 are read. The choice is saved as the `theme` key, which
earlier versions skip. Without `COLORTERM=truecolor` or `24bit`, RGB values are
mapped to the 256 colours. See `docs/themes.md`.

**Fixed.** With `NO_COLOR` the cursor and marked files were invisible: crossterm
writes `ESC[m` in place of a colour, which cancels the attributes set just
before. Colours are now reset in the frame, the cursor and selected rows are
reversed and marks underlined.

**Changed.** Eight interface colours (files, data columns, keywords, strings,
input fields, the two focused buttons, the key labels) moved by one step in one component, so that a theme
can tell them from their neighbours. Tests that spelled these colours as numbers
name the constants. Cells of kitty images (U+10EEEE) keep their colour, which
holds the image id.

**Sources.** `dos-navigator` follows the DOS Navigator 1.51 screenshot in the
English Wikipedia for the panel, menu bar and key bar; dialogs and the open menu
are from memory. New slots `keybar_bg`, `keybar_fg` and `panel_info` let the key
bar and information row differ from the cursor and file colours.

**How to check.** `cargo test --features test-helpers --lib -- config::themes ui:: settings::`

**Not checked.** No theme has been looked at in a real terminal. The classic
schemes were written from memory and need comparing with screenshots of the
original programs. Windows and Linux builds and coverage run only in CI.

## Русский

**Добавлено.** Options → Colors открывает список: прежние `blue`, `black`, `gray`,
встроенные темы `dos-navigator`, `norton-commander`, `volkov-commander`,
`midnight-commander`, `light`, `high-contrast` и темы из файлов
`themes/*.yaml` рядом с `settings.yaml`. Файл темы задаёт только цвета, не
больше 16 КиБ, читается не более 64 файлов. Выбор сохраняется ключом `theme`,
который прежние версии пропускают. Без `COLORTERM=truecolor` или `24bit` цвета
RGB приводятся к 256. Описание — `docs/themes.ru.md`.

**Исправлено.** При `NO_COLOR` курсор и отмеченные файлы не были видны:
crossterm вместо цвета выводит `ESC[m`, который отменяет только что включённые
атрибуты. Теперь цвета в кадре сбрасываются, курсор и выбранные строки выводятся
инверсией, отметки — подчёркиванием.

**Изменено.** Восемь цветов интерфейса (файлы, столбцы данных, ключевые слова,
строки, поля ввода, две кнопки в фокусе, подписи клавиш) сдвинуты на единицу в одной составляющей,
чтобы тема отличала их от соседних. Тесты, задававшие эти цвета числами,
ссылаются на константы. Ячейки изображений kitty (U+10EEEE) сохраняют цвет: в
нём идентификатор картинки.

**Источники.** `dos-navigator` по панели, строке меню и строке клавиш следует
снимку экрана DOS Navigator 1.51 из английской Wikipedia; диалоги и открытое
меню составлены по памяти. Новые слоты `keybar_bg`, `keybar_fg` и `panel_info`
позволяют строке клавиш и строке сведений отличаться от курсора и файлов.

**Как проверить.** `cargo test --features test-helpers --lib -- config::themes ui:: settings::`

**Не проверено.** Ни одна тема не осмотрена в настоящем терминале. Классические
схемы составлены по памяти, их нужно сравнить со снимками экрана оригинальных
программ. Сборки для Windows и Linux и покрытие проверяет только CI.
