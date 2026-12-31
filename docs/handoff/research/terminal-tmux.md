<!-- Purpose: Research handed over with the review branches. -->

# Спрашивайте терминал, а tmux настраивайте явно

Двухпанельному файловому менеджеру на ratatui + crossterm с embedded PTY нужна интеграция из трёх слоёв: собственный пакет запросов к терминалу при старте, отдельная ветка для multiplexer (он проверяется первым) и разбор OSC из своего PTY. Внутри tmux два удобных механизма по default не работают: **OSC 52 от приложения игнорируется** (`set-clipboard external`), а **kitty keyboard protocol не поддерживается вовсе**. Поэтому clipboard идёт через `tmux load-buffer -w -`, а различимые модификаторы — через `CSI > 4 ; 2 m` и только при `extended-keys-format csi-u`, потому что **crossterm 0.29.0 не разбирает формат `CSI 27;…~`**, который tmux выдаёт по default. Тот же crossterm не должен читать ответы терминала: часть из них он превращает в нажатия клавиш, а на ответе DECRPM зависает разбор ввода. Для «редактор или preview рядом» достаточно `split-window`, `respawn-pane` и `display-popup`, control mode не нужен. Состояние описано на 25 декабря 2026 года; последний release tmux — 3.8a от 9 декабря ([Releases](https://github.com/tmux/tmux/releases)).

Пометки в тексте: «не подтверждено» — источника нет или он вторичный; «вывод» — заключение из источников, не проверенное запуском; «не выполнялось» — код ни разу не запускался. На живом tmux и в настоящих терминалах ни один сценарий из отчёта не проверялся.

## tmux: версия решает, что доступно

### Releases и то, что в них изменилось

Даты по [GitHub Releases](https://github.com/tmux/tmux/releases), изменения по [CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES).

| Версия            | Дата                                                                                                          | Важное для TUI                                                                                                                                              |
| ----------------- | ------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 3.3 / 3.3a        | 2022-06-01 / 06-09                                                                                            | option `allow-passthrough`; `display-popup -B -b -s -S -T -e`; capability для OSC 7                                                                         |
| 3.4               | 2024-02-13                                                                                                    | SIXEL (`--enable-sixel`), OSC 8, `allow-passthrough all`, пометки OSC 133, выбор clipboard в OSC 52                                                         |
| 3.5 / 3.5a        | 2024-09-27 / 10-05                                                                                            | переработанные extended keys (mode 2), `extended-keys-format`, `escape-time` 10 ms вместо 500, option `allow-set-title`                                     |
| 3.6 / 3.6a / 3.6b | 2025-11-26 / 12-05 / 2026-05-20                                                                               | `display-popup -k`, focus events вокруг popup, mode 2031, `input-buffer-size`, `COLORTERM`, определение OSC 52 по device attributes, format `sixel_support` |
| 3.7 / 3.7a–c      | 2026-06-26 / 07-01, 08-17                                                                                     | floating panes (`new-pane`), mode 2026 и ответ на DECRQM 2026, `get-clipboard`, OSC 52 в popup, OSC 9;4                                                     |
| 3.8 / 3.8a        | 2026-09-09 / 12-09                                                                                            | `mouse on` по default, hooks-monitors, `split-window -T -W`, `respawn-pane -E` (пустая pane), новый формат layout                                           |
| 3.9               | **не выпущен** (`next-3.9` в [configure.ac](https://raw.githubusercontent.com/tmux/tmux/master/configure.ac)) | kitty graphics (`--enable-images`), `display-popup` становится modal floating pane, OSC 7501                                                                |

### Обнаружение, вложенность и SSH

В pane tmux задаёт `TERM` (значение `default-terminal`), `TERM_PROGRAM=tmux`, `TERM_PROGRAM_VERSION`, `COLORTERM=truecolor`, `TMUX=<socket_path>,<server_pid>,<session_id>` ([environ.c](https://raw.githubusercontent.com/tmux/tmux/master/environ.c)) и `TMUX_PANE` вида `%N` ([man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)). `TERM_PROGRAM` экспортируется с 3.2, `COLORTERM` — с 3.6 ([CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)). На `CSI > q` (XTVERSION) tmux отвечает `DCS >|tmux <version> ST` ([input.c](https://raw.githubusercontent.com/tmux/tmux/master/input.c), строка есть уже в [3.2](https://raw.githubusercontent.com/tmux/tmux/3.2/input.c)).

Это два разных вопроса, и смешивать их нельзя. **`$TMUX` и `$TMUX_PANE` говорят, можно ли вызывать команды `tmux`; ответ XTVERSION говорит, стоит ли tmux между приложением и экраном.** При SSH из local tmux переменные на удалённую сторону по default не переносятся, доходит только `TERM`, поэтому остаётся XTVERSION (вывод). `TERM=screen*`/`tmux*` — слабый признак: так выглядит и GNU screen, а `default-terminal` настраивается.

`TMUX` бывает устаревшей (процесс пережил server или унаследовал чужое окружение). Перед первым использованием стоит выполнить `tmux display-message -p -t "$TMUX_PANE" '#{pane_id}'`, а во всех командах всегда указывать `-t "$TMUX_PANE"`, иначе команда попадёт в pane, активную в этот момент (вывод). При вложенности на XTVERSION отвечает внутренний tmux; глубину надёжно узнать нельзя, косвенный признак — `#{client_termname}`, начинающийся с `tmux` или `screen`.

### Panes, windows, popup и hooks

Синтаксис 3.8a ([man](https://raw.githubusercontent.com/tmux/tmux/3.8a/tmux.1)):

```
display-popup [-BCEkN] [-b border-lines] [-c client] [-d dir] [-e VAR=value] [-h height]
              [-s style] [-S border-style] [-t pane] [-T title] [-w width] [-x pos] [-y pos]
              [shell-command [argument ...]]
split-window  [-bdEfhIkPvWZ] [-c dir] [-e env] [-F format] [-l size] [-t pane] [-T title] [command ...]
respawn-pane  [-Ek] [-c dir] [-e env] [-t pane] [command ...]
send-keys     [-FHKlMRX] [-c client] [-N count] [-t pane] [key ...]
```

`display-popup` появился в 3.2. `-E` закрывает popup при выходе команды, `-EE` — только при успехе, `-C` закрывает открытый popup, `-d` задаёт каталог, `-w`/`-h` принимают проценты (default — половина терминала), `-x`/`-y` задают позицию. У `split-window` `-h` ставит pane сбоку, `-b` — слева или сверху, `-f` — на всю высоту или ширину, `-d` не переключает focus, `-Z` делает zoom, `-W` (3.8+) ждёт выхода команды и возвращает её status. `split-window`, `respawn-pane`, `new-window` и `display-popup` принимают команду несколькими аргументами и **запускают её напрямую, без `sh -c`**, что убирает quoting имён файлов ([man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)). `send-keys` без `-l` толкует строки как имена клавиш, с `-l` передаёт их буквально.

Pane options (`set-option -p`) существуют с 3.0, пользовательские options `@name` — давно, многие hooks стали pane и window options в 3.2 ([CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)). `set-hook [-agpRuw] hook command` в 3.8 получил monitors `-B name:what:format` (format проверяется раз в секунду), user events `-E` и `-T`; `wait-for -E` ждёт hooks. `pane-focus-in`/`pane-focus-out` срабатывают только при `focus-events on` ([man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)).

Рецепты ниже — вывод из man page, **не выполнялись**.

```sh
# редактор в соседней pane; при выходе редактора pane закрывается сама
id=$(tmux split-window -h -d -P -F '#{pane_id}' -t "$TMUX_PANE" -c "$dir" -- nvim "$file")
tmux select-pane -t "$id"            # перевести focus
tmux select-pane -t "$TMUX_PANE"     # вернуть focus явно

# переиспользуемая preview pane, помеченная user option
tmux set-option -p -t "$id" @fm_role preview
tmux list-panes -F '#{pane_id} #{@fm_role}'
tmux respawn-pane -k -t "$id" -- less -R -- "$file"

# модальное действие и каталог соседней pane
tmux display-popup -E -d "$dir" -w 80% -h 80% -t "$TMUX_PANE" -- less -R -- "$file"
tmux display-message -p -t "$other" '#{pane_current_path}'
```

Три ловушки (вывод). Переменная `EDITOR` может содержать аргументы, и при прямом запуске её нужно разбить на слова самому. Popup до 3.8 включительно не является pane, поэтому команды из него адресуют сохранённый ID. `send-keys` с `cd` в чужую pane нельзя отправлять без проверки `#{pane_current_command}`: там может работать редактор.

Готовый образец popup-режима — fzf: `--popup` требует tmux 3.3+ или Zellij 0.44+, а вне multiplexer игнорируется ([fzf.1](https://github.com/junegunn/fzf/blob/master/man/man1/fzf.1)). Возможности fzf проверяет вызовом `list-commands new-pane`, а не по номеру версии, и не использует floating pane без `$TMUX_PANE`, чтобы не повесить client ([tmux.go](https://github.com/junegunn/fzf/blob/master/src/tmux.go), [tmux#5384](https://github.com/tmux/tmux/issues/5384)). `new-pane` не блокируется и не возвращает status, поэтому fzf ждёт `tmux wait-for`. На 3.7b floating pane поверх zoomed window роняет server ([там же](https://github.com/junegunn/fzf/blob/master/src/tmux.go)).

### Passthrough и clipboard

`set-clipboard` принимает `on | external | off`, default — `external` с 2.6 ([wiki Clipboard](https://github.com/tmux/tmux/wiki/Clipboard)). **При `external` tmux сам ставит clipboard, но OSC 52 от приложения отбрасывает**: в [input.c](https://raw.githubusercontent.com/tmux/tmux/master/input.c) обработчик выходит, если значение не `on`. Команды `load-buffer -w` и `set-buffer -w` отправляют buffer в clipboard терминала через OSC 52 (с 3.2, path `-` означает stdin) ([CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)). Внешнему терминалу нужна capability `Ms` (для `TERM=xterm*` она есть по default) или `terminal-features …:clipboard`; проверка — `tmux info | grep Ms:`. При nested tmux внешнему нужен `set-clipboard on`, внутреннему — настроенный `Ms` ([wiki](https://github.com/tmux/tmux/wiki/Clipboard)). `copy-command` и `copy-pipe` без аргумента (с 3.2) относятся к copy mode самого tmux и приложению для копирования не нужны.

Последовательности:

```
OSC 52:        ESC ] 52 ; c ; <base64> BEL
passthrough:   ESC P tmux ; <последовательность, где каждый ESC удвоен> ESC \
```

`allow-passthrough off | on | all` появился в 3.3, `all` — в 3.4; `on` пропускает только из видимой pane, `all` — и из невидимой ([man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)). Default — off во всех проверенных tags 3.3–3.8 ([options-table.c](https://raw.githubusercontent.com/tmux/tmux/3.8/options-table.c)). Passthrough минует модель экрана tmux, поэтому позиция cursor и перерисовка остаются на совести приложения. Длина одной последовательности ограничена `input-buffer-size`: option с 3.6, default 1048576 байт ([options-table.c](https://raw.githubusercontent.com/tmux/tmux/master/options-table.c)). Лимиты OSC 52 у самих терминалов надёжно не установлены: цифра 74994 байта base64 встречается в [одном блоге](https://derrekito.github.io/posts/tmux-osc52-clipboard-ssh/).

Отсюда порядок копирования пути (вывод). Если `$TMUX` действителен, выполнить `tmux load-buffer -w -` (так делают [helix](https://github.com/helix-editor/helix/blob/master/helix-view/src/clipboard.rs) и [neovim](https://github.com/neovim/neovim/blob/master/runtime/autoload/provider/clipboard.vim) при tmux ≥ 3.2). Иначе в local сессии — системный clipboard, по SSH — OSC 52. Если XTVERSION показывает tmux, а команды недоступны (tmux остался на другой стороне SSH), отправить и простой OSC 52, и passthrough-вариант и подсказать пользователю `set -g set-clipboard on`. Подтверждения у OSC 52 нет, поэтому сообщать следует «отправлено», а не «скопировано».

### Клавиатура

**tmux не реализует kitty keyboard protocol**: PR [#4912](https://github.com/tmux/tmux/pull/4912) закрыт 2026-06-18 без merge, продолжение [#5405](https://github.com/tmux/tmux/pull/5405) тоже; `CSI ? u` не получает ответа ([input.c](https://raw.githubusercontent.com/tmux/tmux/master/input.c)). Доступен xterm modifyOtherKeys.

`extended-keys off | on | always`: default off, option с 3.2, `always` с 3.2a, переработка и mode 2 — в 3.5 ([CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)). При `on` приложение само просит режим: `CSI > 4 ; 1 m` или `CSI > 4 ; 2 m`, сброс — `CSI > 4 n` или `CSI > 4 ; 0 m`; при `off` запрос игнорируется; `always` принудительно включает mode 1 ([input.c](https://raw.githubusercontent.com/tmux/tmux/master/input.c)). `extended-keys-format xterm | csi-u` (3.5) определяет вид клавиши: `C-S-a` — это `CSI 27;6;65~` или `CSI 65;6u`, default — **xterm** ([options-table.c 3.5](https://raw.githubusercontent.com/tmux/tmux/3.5/options-table.c)). Внешнему терминалу нужна feature `extkeys`: `set -as terminal-features 'xterm*:extkeys'` ([wiki](https://raw.githubusercontent.com/wiki/tmux/tmux/Modifier-Keys.md)). Режим pane показывает format `pane_key_mode`.

Без extended keys `C-i` неотличим от `Tab`, `C-m` от `Enter`; `C-Left` и `S-Left` различимы и так ([wiki Modifier Keys](https://github.com/tmux/tmux/wiki/Modifier-Keys)). `Shift+Enter` дойдёт, только если его передаёт внешний терминал и включены extended keys, иначе это обычный `\r`; `Alt+key` приходит как `ESC key`. `escape-time` равен 500 ms до 3.4 включительно и 10 ms с 3.5 ([options-table.c 3.4](https://raw.githubusercontent.com/tmux/tmux/3.4/options-table.c)), поэтому на старых версиях одиночный Esc ощущается с задержкой.

Исходник crate 0.29.0 проверен при подготовке отчёта: ветка `CSI … ~` в [parse.rs](https://raw.githubusercontent.com/crossterm-rs/crossterm/0.29/src/event/sys/unix/parse.rs) не знает кода 27 и возвращает ошибку, то есть **изменённая клавиша в формате xterm теряется**; `CSI … u` разбирается. В master поддержка `CSI 27~` добавлена ([parse.rs](https://raw.githubusercontent.com/crossterm-rs/crossterm/master/src/event/sys/unix/parse.rs)). Поэтому с 0.29 приложение просит `CSI > 4 ; 2 m` лишь тогда, когда `tmux show -sv extended-keys-format` вернул `csi-u`. Отдельный риск (вывод): при `extended-keys always` вместе с форматом xterm клавиши могут теряться и без запроса, это должна ловить команда диагностики.

### Focus, mouse, цвет, underline, ссылки, titles

| Возможность                     | Что настраивать в tmux                                           | С какой версии                                             | Источник                                                                              |
| ------------------------------- | ---------------------------------------------------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Focus events (`CSI ? 1004 h`)   | `focus-events on` (default off), после изменения detach и attach | вход и выход из popup — 3.6                                | [man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)                      |
| Mouse (1000/1002/1006)          | `mouse`                                                          | default on с 3.8; drag в alternate screen исправлен в 3.6a | [CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)                 |
| Truecolor                       | `terminal-features …:RGB`                                        | `Tc` тоже поддерживается; `COLORTERM` с 3.6                | [FAQ](https://raw.githubusercontent.com/wiki/tmux/tmux/FAQ.md)                        |
| Synchronized output (mode 2026) | feature `sync` (capability `Sync`)                               | приложения и DECRQM — **3.7**; исправления 3.7b, 3.8       | [CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)                 |
| Underline styles и цвет         | feature `usstyle` (`Smulx`, `Setulc`)                            | версия не установлена                                      | [tty-features.c](https://raw.githubusercontent.com/tmux/tmux/master/tty-features.c)   |
| OSC 8                           | feature `hyperlinks`                                             | 3.4; copy mode — 3.5; popup — 3.7                          | [CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)                 |
| OSC 7                           | format `pane_path`; наружу при `set-titles on`                   | capability с 3.3                                           | [man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)                      |
| OSC 133                         | `next-prompt`, `previous-prompt`                                 | 3.4; события — 3.8; вывод команды в copy mode — 3.9        | [CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)                 |
| Titles                          | `set-titles` off, `allow-rename` off, `allow-set-title` on       | последняя — 3.5                                            | [options-table.c](https://raw.githubusercontent.com/tmux/tmux/master/options-table.c) |

Cursor, mode 2026 и OSC работают «изнутри» pane, а доходит ли эффект до экрана, зависит от `terminal-features` (полный список: `256, RGB, clipboard, ccolour, cstyle, extkeys, focus, hyperlinks, mouse, osc7, overline, rectfill, sixel, strikethrough, sync, title, usstyle, margins, progressbar` — [man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)). На DECRQM 2026 tmux отвечает по своему состоянию, а не по возможностям внешнего терминала ([tmux#5470](https://github.com/tmux/tmux/issues/5470)).

OSC 7 задаёт `#{pane_path}`, но `#{pane_current_path}` берётся из процесса. Чтобы новые splits открывались в каталоге активной панели, приложению нужно менять собственный cwd (вывод). `select-pane` и `rename-window` существуют давно; `rename-window` отключает `automatic-rename` для window ([man](https://raw.githubusercontent.com/tmux/tmux/master/tmux.1)), поэтому window лучше не переименовывать без настройки пользователя, а title ставить через OSC 2 (`ESC ] 2 ; title BEL`).

### Графика и control mode

В выпущенных версиях sixel работает нативно, если tmux собран с `--enable-sixel` и внешний терминал заявлен как sixel; format `#{sixel_support}` появился в 3.6 ([CHANGES](https://raw.githubusercontent.com/tmux/tmux/master/CHANGES)). Kitty graphics до 3.9 проходит только через passthrough, и надёжны лишь **Unicode placeholders** (символ U+10EEEE): они перемещаются и исчезают вместе с текстом pane ([kitty graphics](https://sw.kovidgoyal.net/kitty/graphics-protocol/)). Yazi советует `allow-passthrough on`, `input-buffer-size 104857600` и `update-environment` для `TERM` и `TERM_PROGRAM` ([Image Preview](https://yazi-rs.github.io/docs/image-preview)). iTerm2 inline images под tmux возможны только через passthrough; их поведение первичными источниками не подтверждено. Порядок выбора (вывод): placeholders → sixel → half-blocks.

Control mode (`tmux -CC`) — текстовый протокол с ответами `%begin … %end/%error` для эмуляторов, которые рисуют panes нативно ([wiki](https://github.com/tmux/tmux/wiki/Control-Mode)); так делает [iTerm2](https://iterm2.com/documentation-tmux-integration.html). **Файловому менеджеру внутри pane он не нужен**: для слежения за изменениями в 3.8+ есть monitor hooks и `wait-for -E`, а держать ради этого control client избыточно (вывод).

## Другие multiplexers и терминалы

### Zellij и GNU screen ведут себя иначе, чем tmux

Zellij 0.46.2 (2026-12-23) задаёт `ZELLIJ`, `ZELLIJ_SESSION_NAME`, `ZELLIJ_SESSION_ID`, `ZELLIJ_SOCKET_DIR` ([envs.rs](https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/src/envs.rs)) и `ZELLIJ_PANE_ID`. Команды `zellij run` (`-f`, `-i`, `--direction`, `--cwd`, `--block-until-exit`, `-c`) и `zellij action edit <FILE>` (`--floating`, `--in-place`, `--line-number`) дают тот же набор, что и tmux ([cli.rs](https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/src/cli.rs)). Возврат ID новой pane появился в 0.44.0 (2026-03-23), kitty graphics и OSC 133 — в 0.45.0 (2026-08-20), пересылка OSC 7 наружу — в 0.46.0 ([CHANGELOG](https://raw.githubusercontent.com/zellij-org/zellij/main/CHANGELOG.md)). Zellij разбирает вывод сам: OSC 52 он исполняет, неизвестные OSC игнорирует, а **tmux-passthrough для него обработчика не имеет** ([grid.rs](https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-server/src/panes/grid.rs)). Протокол изображений под ним определяют запросом, а не по `TERM_PROGRAM` внешнего терминала (вывод).

GNU screen обнаруживается по `STY` ([man](https://manpages.debian.org/testing/screen/screen.1.en.html)). Truecolor есть с 5.0.0 и включается командой `truecolor on` ([LWN](https://lwn.net/Articles/987700/)), OSC 52 — с 5.0.4 (2026-12-21) ([FOSS Force](https://fossforce.com/2026/12/gnu-screen-5-0-4-brings-osc-52-clipboard-support-and-a-nethack-revival/)). Код 4.9.1 передаёт DCS на дисплей без разбора, APC превращает в hardstatus, а modes 1004 и 2026 не обрабатывает ([ansi.c](https://sources.debian.org/data/main/s/screen/4.9.1-3/ansi.c)). Следствие (вывод): kitty graphics query под screen 4.x не отправлять, а OSC 52 в старых версиях передавать через DCS частями.

### Открыть split можно не везде

| Терминал         | Команда                                                         | Условие и источник                                                                                                                                                                                                                                                                        |
| ---------------- | --------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| kitty (0.51.1)   | `kitten @ launch --type=tab …`                                  | `allow_remote_control` или `remote_control_password`, `listen_on`; есть `KITTY_WINDOW_ID`, `KITTY_LISTEN_ON` ([docs](https://sw.kovidgoyal.net/kitty/remote-control/))                                                                                                                    |
| WezTerm          | `wezterm cli split-pane --right --percent 50 --cwd DIR -- cmd`  | pane из `WEZTERM_PANE` ([docs](https://wezterm.org/cli/cli/split-pane.html))                                                                                                                                                                                                              |
| Windows Terminal | `wt -w 0 split-pane -V -d DIR --size 0.4 cmd`                   | `-w 0` — **последнее использованное** окно, не обязательно текущее; из WSL через `cmd.exe /c wt.exe` ([docs](https://learn.microsoft.com/en-us/windows/terminal/command-line-arguments))                                                                                                  |
| Ghostty (1.4.0)  | AppleScript (splits); GTK `+new-window`, `+new-tab`             | AppleScript в статусе preview, отключается `macos-applescript=false` ([1.3.0](https://raw.githubusercontent.com/ghostty-org/website/main/docs/install/release-notes/1-3-0.mdx), [1.4.0](https://raw.githubusercontent.com/ghostty-org/website/main/docs/install/release-notes/1-4-0.mdx)) |
| iTerm2           | AppleScript `split horizontally with default profile command …` | AppleScript помечен deprecated, замена — Python API ([docs](https://iterm2.com/documentation-scripting.html))                                                                                                                                                                             |
| Alacritty        | `alacritty msg create-window`                                   | только окна ([CHANGELOG](https://docs.rs/crate/alacritty/0.13.2/source/CHANGELOG.md))                                                                                                                                                                                                     |

### Таблица «возможность × терминал»

✔ — подтверждено источником; (✔), (✘) — общеизвестно или вывод, **не подтверждено**; ~ — частично; ? — не выяснено. KT kitty, WZ WezTerm, GH Ghostty, IT iTerm2, AL Alacritty, FT foot, WT Windows Terminal, VT VTE (GNOME Terminal и родственные), KO Konsole.

| Возможность                | KT                | WZ                        | GH                                  | IT              | AL               | FT           | WT           | VT            | KO       |
| -------------------------- | ----------------- | ------------------------- | ----------------------------------- | --------------- | ---------------- | ------------ | ------------ | ------------- | -------- |
| Truecolor                  | (✔)               | (✔)                       | ✔                                   | ✔               | (✔)              | (✔)          | (✔)          | (✔)           | ✔        |
| Kitty keyboard             | ✔ 0.20.0          | ~ `enable_kitty_keyboard` | ✔ вторичн.                          | ✔ 3.6 вторичн.  | ✔ 0.13.0         | ✔ 1.10.2+    | ✔ 1.25       | ✘             | ✔ master |
| OSC 52 запись              | (✔)               | ✔                         | ✔                                   | ✔ по настройке  | ✔                | ✔            | ✔            | ✘             | ✔        |
| OSC 52 чтение              | ~ с вопросом      | ✘                         | ~ с вопросом                        | ?               | ~ выкл. с 0.13.0 | ✔            | (✘)          | ✘             | ?        |
| OSC 8                      | (✔)               | ✔                         | ✔                                   | ✔               | ✔ 0.11.0         | ✔            | ✔            | ✔             | ✔        |
| OSC 7                      | (✔)               | ✔                         | ✔                                   | ✔               | (✘)              | ✔            | ✔            | ✔             | ?        |
| OSC 9;9                    | ?                 | ?                         | ✘                                   | ?               | (✘)              | ✘            | ✔            | ?             | ?        |
| OSC 133                    | (✔)               | ✔                         | ✔                                   | (✔)             | (✘)              | ✔ A, C, D    | ✔ A–D        | ✔             | ✔        |
| OSC 9 (notify)             | (✔)               | ✔                         | ✔                                   | ✔               | (✘)              | ✔ 1.8.0      | (✘)          | ?             | ?        |
| OSC 777 / 99               | ✔ / ✔             | ✔ / (✘)                   | ✔ / ✘                               | ? / ?           | (✘) / (✘)        | ✔ / ✔ 1.18.0 | ~ / (✘)      | ~ / (✘)       | ✔ / ✔    |
| Mode 2026                  | ✔                 | ✔                         | ✔                                   | ✔               | ✔ 0.13.0         | ✔ 1.8.0      | ✔ 1.23–1.24  | ?             | ✔        |
| Mode 2027                  | ?                 | ?                         | ✔                                   | ?               | (✘)              | ✔ 1.16.0     | ✔            | ?             | ?        |
| Sixel                      | (✘)               | ✔                         | ✘                                   | ✔               | ✘                | ✔            | ✔ 1.22       | (✘)           | ✔        |
| Kitty graphics             | ✔                 | ✔                         | ✔                                   | ?               | (✘)              | (✘)          | (✘)          | (✘)           | ✔        |
| OSC 1337 images            | (✘)               | ✔                         | ✘                                   | ✔               | (✘)              | (✘)          | ✘            | ✘             | ✔        |
| Bracketed paste            | (✔)               | (✔)                       | ✔                                   | ✔               | ✔                | ✔            | ✔            | ✔             | (✔)      |
| Focus events               | (✔)               | (✔)                       | ✔                                   | ✔               | ✔                | ✔            | ✔            | ✔             | (✔)      |
| SGR mouse 1006             | (✔)               | (✔)                       | ✔                                   | (✔)             | ✔                | ✔            | ✔            | ✔             | (✔)      |
| Переменная для обнаружения | `KITTY_WINDOW_ID` | `WEZTERM_PANE`            | `TERM_PROGRAM=ghostty`, `GHOSTTY_*` | `TERM_FEATURES` | ?                | ?            | `WT_SESSION` | `VTE_VERSION` | ?        |

| Возможность            | tmux 3.8a                         | Zellij 0.46                  | screen 5.0.4     |
| ---------------------- | --------------------------------- | ---------------------------- | ---------------- |
| Truecolor              | ✔ при `RGB`                       | (✔)                          | ~ `truecolor on` |
| Kitty keyboard         | ✘                                 | ~ только disambiguate (0.41) | (✘)              |
| OSC 52 от приложения   | только `set-clipboard on`         | ✔                            | ✔                |
| OSC 8                  | ✔ 3.4                             | ✔                            | (✘)              |
| OSC 7 / OSC 133        | ✔ / ✔                             | ✔ / ✔                        | ? (в 4.9.1 ✘)    |
| Mode 2026 / 2027       | ✔ 3.7 / ✘                         | ✔ / ✔                        | ? (в 4.9.1 ✘)    |
| Sixel / kitty graphics | ~ при сборке / только passthrough | ~ если умеет host / ✔        | ✘ / ✘            |
| Focus events           | `focus-events on`                 | ✔                            | ? (в 4.9.1 ✘)    |
| Обнаружение            | `TMUX`, XTVERSION                 | `ZELLIJ`                     | `STY`            |

Источники по колонкам: [kitty changelog](https://raw.githubusercontent.com/kovidgoyal/kitty/master/docs/changelog.rst); [WezTerm escape sequences](https://wezterm.org/escape-sequences.html), sixel — [вторичная матрица](https://terminal.ninja/tools/linux-terminal-feature-support/); Ghostty [osc.zig](https://raw.githubusercontent.com/ghostty-org/ghostty/main/src/terminal/osc.zig), [modes.zig](https://raw.githubusercontent.com/ghostty-org/ghostty/main/src/terminal/modes.zig), [sixel](https://github.com/ghostty-org/ghostty/discussions/2496); iTerm2 [feature reporting](https://iterm2.com/feature-reporting/) и [escape codes](https://iterm2.com/documentation-escape-codes.html), kitty keyboard — [terminfo.dev](https://terminfo.dev/extensions/kitty-keyboard-protocol); Alacritty [CHANGELOG](https://raw.githubusercontent.com/alacritty/alacritty/master/CHANGELOG.md); foot [ctlseqs](https://codeberg.org/dnkl/foot/raw/branch/master/doc/foot-ctlseqs.7.scd); Windows Terminal [parser](https://raw.githubusercontent.com/microsoft/terminal/main/src/terminal/parser/OutputStateMachineEngine.hpp), [1.22 sixel](https://devblogs.microsoft.com/commandline/windows-terminal-preview-1-22-release), [2026](https://github.com/microsoft/terminal/pull/18826), [kitty keyboard](https://github.com/microsoft/terminal/discussions/19947); VTE [parser](https://raw.githubusercontent.com/GNOME/vte/master/src/parser-osc.hh), [kitty keyboard](https://gitlab.gnome.org/GNOME/vte/-/issues/2601), [OSC 52](https://gitlab.gnome.org/GNOME/vte/-/issues/2495); Konsole [Vt102Emulation.cpp](https://raw.githubusercontent.com/KDE/konsole/master/src/Vt102Emulation.cpp) (master, номер release не выяснен).

Из таблицы следует безопасная база: truecolor, bracketed paste, SGR mouse, OSC 8. Запись OSC 52 почти универсальна, но **VTE её не поддерживает**, поэтому нужен второй путь. Отдельный случай — Windows: ConPTY не прозрачен, по сторонним отчётам системный отбрасывает kitty APC, а поставляемый с пакетом 1.25 пропускает ([wispterm#706](https://github.com/xuzhougeng/wispterm/pull/706)); ответ kitty на входе теряется ([terminal#20953](https://github.com/microsoft/terminal/pull/20953)). Официального списка пропускаемых последовательностей нет.

## Определение возможностей: один пакет, свой читатель

### Почему crossterm нельзя читать ответы

В 0.29.0 `ESC ]` превращается в `Alt+]`, `ESC P` — в `Alt+Shift+P`, а для `CSI ? …` понимаются только финальные `u` и `c`: ответ DECRPM `CSI ? 2026 ; 2 $ y` оставляет parser в ожидании следующих байтов ([parse.rs 0.29](https://raw.githubusercontent.com/crossterm-rs/crossterm/0.29/src/event/sys/unix/parse.rs)). В master это названо причиной проглоченного ввода и исправлено ([parse.rs](https://raw.githubusercontent.com/crossterm-rs/crossterm/master/src/event/sys/unix/parse.rs)). `supports_keyboard_enhancement()` ждёт до 2000 ms, а исправление зависания «на `?u` ответили, на DA1 нет» числится в [Unreleased](https://raw.githubusercontent.com/crossterm-rs/crossterm/master/CHANGELOG.md). Значит, **все запросы выполняются до первого `event::poll`/`event::read`, собственным кодом**; `read` и `poll` нельзя вызывать из разных потоков и смешивать с `EventStream` ([docs](https://docs.rs/crossterm/latest/crossterm/event/index.html)).

### Запросы и ответы

| Что узнаём         | Запрос                                        | Ответ                                                                                   |
| ------------------ | --------------------------------------------- | --------------------------------------------------------------------------------------- |
| Kitty keyboard     | `CSI ? u`                                     | `CSI ? flags u` ([spec](https://sw.kovidgoyal.net/kitty/keyboard-protocol/))            |
| XTVERSION          | `CSI > 0 q`                                   | `DCS > \| text ST` ([ctlseqs](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html)) |
| DA1                | `CSI c`                                       | `CSI ? … c`, параметр `4` — sixel                                                       |
| DA2                | `CSI > c`                                     | `CSI > Pp ; Pv ; Pc c`                                                                  |
| DECRQM 2026, 2027  | `CSI ? 2026 $ p`                              | `CSI ? 2026 ; Pm $ y`; 0 неизвестен, 1 set, 2 reset, 3 и 4 — постоянно set или reset    |
| Размеры в пикселях | `CSI 14 t`, `CSI 16 t`, `CSI 18 t`            | `CSI 4;h;w t`, `CSI 6;h;w t`, `CSI 8;rows;cols t`                                       |
| Цвет фона          | `OSC 11 ; ? ST`                               | `OSC 11 ; rgb:RRRR/GGGG/BBBB` с тем же terminator                                       |
| Terminfo           | `DCS + q <hex имя> ST`                        | `DCS 1 + r <hex>=<hex> ST` или `DCS 0 + r ST`                                           |
| Kitty graphics     | `ESC _G i=31,s=1,v=1,a=q,t=d,f=24;AAAA ESC \` | `ESC _G i=31;OK ESC \` ([spec](https://sw.kovidgoyal.net/kitty/graphics-protocol/))     |

Для mode 2026 отсутствие ответа или `0` означает отсутствие поддержки, `4` — «не использовать» ([spec](https://gist.github.com/christianparpart/d8a62cc1ab659194337d73e399004036)). XTGETTCAP (`RGB` = `524742`, `Ms` = `4D73`, `TN` = `544E`) полезен лишь как дополнение. iTerm2 дополнительно отвечает на `OSC 1337 ; Capabilities` ([feature reporting](https://iterm2.com/feature-reporting/)). tmux отвечает сам: DA1 `CSI ? 1;2 c` (с images — `1;2;4`, при `set-clipboard on` добавляется `52`), DA2 `CSI > 84;0;0 c`, DECRQM 2027 — `0` ([input.c](https://raw.githubusercontent.com/tmux/tmux/master/input.c)).

### Порядок старта и ловушки

Алгоритм (вывод). Если stdin или stdout не TTY либо `TERM=dumb`, ничего не спрашивать. Затем прочитать переменные `TMUX`, `ZELLIJ`, `STY` — **multiplexer проверяется раньше эмулятора**, потому что `TERM_PROGRAM` и `KITTY_WINDOW_ID` наследуются сквозь tmux и SSH. Затем включить raw mode и одной записью отправить пакет с DA1 последним:

```rust
// Kitty graphics query добавляется только при нужде в картинках и не под screen.
const PROBE: &[u8] = b"\x1b[?u\x1b[>0q\x1b[?2026$p\x1b[?2027$p\x1b[16t\x1b[14t\x1b]11;?\x1b\\\x1b[c";
```

Читать своим state machine до `CSI ? … c`. Нужен ещё один общий защитный срок: события «ответа не будет» не существует, а некоторые multiplexers не отвечают и на DA1 ([dvtm#21](https://github.com/termstead/dvtm/issues/21)); это обоснование стоит записать комментарием в коде и ждать блокирующим poll по fd, без `sleep`. Практика сроков расходится: helix — 100 ms ([termina.rs](https://github.com/helix-editor/helix/blob/master/helix-tui/src/backend/termina.rs)), terminal-colorsaurus — 1 с, yazi — 3 с ([probe.rs](https://github.com/sxyazi/yazi/blob/main/yazi-emulator/src/probe.rs)). Разумный компромисс — около 1 с с настройкой для SSH (вывод). DA1 не гарантирует порядка: некоторые terminals отвечают на него раньше остального ([bb#10301](https://github.com/get-bb/bb/issues/10301)), поэтому поздние OSC 11 и CPR нужно отфильтровывать и в event loop — именно такой баг был у broot ([broot#854](https://github.com/Canop/broot/issues/854)). Байты, набранные пользователем во время опроса, следует сохранить. На macOS поведение `poll`/`kqueue` на `/dev/tty` требует отдельной проверки (не подтверждено).

Готовые crates делают отдельные round-trips и тоже должны вызываться до event reader: `ratatui-image` 12.0.0 (`Picker::from_query_stdio` «Must be called before reading events from stdin», [docs](https://docs.rs/ratatui-image/latest/ratatui_image/picker/struct.Picker.html)), terminal-colorsaurus 1.0.3 ([docs](https://docs.rs/terminal-colorsaurus/latest/terminal_colorsaurus/)). Типизированный parser последовательностей есть в termina 0.4.0 ([docs](https://docs.rs/termina/latest/termina/)).

Цвет выбирается так (вывод): config и CLI → `NO_COLOR` (непустой отключает ANSI-цвет, но не bold и underline, [no-color.org](https://no-color.org/)) → `CLICOLOR_FORCE` → TTY и `TERM=dumb` → `COLORTERM=truecolor|24bit` → `TERM=*-256color`. `COLORTERM` по default не проходит через SSH и sudo ([termstandard](https://raw.githubusercontent.com/termstandard/colors/master/README.md)).

### Включение и выключение режимов

Kitty keyboard включается `CSI > flags u`, выключается `CSI < u`; flags: 1 disambiguate, 2 event types, 4 alternate keys, 8 all keys as escapes, 16 associated text; у main и alternate screen стеки раздельные ([spec](https://sw.kovidgoyal.net/kitty/keyboard-protocol/)). Для файлового менеджера достаточно `DISAMBIGUATE_ESCAPE_CODES | REPORT_ALTERNATE_KEYS`: второе важно для горячих клавиш при нелатинской раскладке (вывод; в [Unreleased](https://raw.githubusercontent.com/crossterm-rs/crossterm/master/CHANGELOG.md) числится потеря Shift+F1–F12 в iTerm2 именно с этим flag). На Windows `PushKeyboardEnhancementFlags` возвращает `Unsupported` ([event.rs](https://raw.githubusercontent.com/crossterm-rs/crossterm/0.29/src/event.rs)), а события Release приходят всегда, поэтому действовать следует только по `KeyEventKind::Press | Repeat` ([minus#140](https://github.com/AMythicDev/minus/issues/140)).

Остальное есть в crossterm: `BeginSynchronizedUpdate`/`EndSynchronizedUpdate` (`CSI ? 2026 h`/`l`), `EnableBracketedPaste` (`CSI ? 2004 h`), `EnableFocusChange` (`CSI ? 1004 h`, события `CSI I`/`CSI O`), `EnableMouseCapture` с SGR mouse; OSC 52 — за feature `osc52`, не входящей в default. Кадр всегда обрамляется mode 2026: неизвестный DECSET терминалы игнорируют. Mode 2027 включается `CSI ? 2027 h`, но он меняет подсчёт ширины, а источники расходятся, включён ли он по default, поэтому без согласования с расчётом ширины в ratatui его лучше не трогать (вывод). OSC 8 (`OSC 8 ; id=X ; URI ST` … `OSC 8 ; ; ST`, [spec](https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda)) внутри `Cell` ломает расчёт ширины и diff в ratatui ([ratatui#2854](https://github.com/ratatui/ratatui/issues/2854)).

Восстановление при обычном выходе, panic и перед запуском внешней программы: End sync → pop keyboard flags или `CSI > 4 m` (в tmux — `CSI > 4 n`) → отключить mouse, focus, paste → leave alternate screen → disable raw mode. Делает ли это `ratatui::restore()` для дополнительных режимов, не проверено; выполнять явно. При `panic = "abort"` `Drop` не выполняется, но panic hook вызывается до завершения процесса, поэтому восстанавливать терминал нужно именно в hook (свойство Rust, по источникам отдельно не проверялось).

## Embedded PTY: вы сами становитесь терминалом

### Форматы shell integration

| Семейство | Последовательности                                                                                                                                                                         |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| OSC 7     | `ESC ] 7 ; file://HOST/PATH ST` ([WezTerm](https://wezterm.org/shell-integration.html)); у kitty scheme `kitty-shell-cwd://` ([kitty](https://sw.kovidgoyal.net/kitty/shell-integration/)) |
| OSC 133   | `A` начало prompt, `B` начало ввода, `C` начало вывода, `D[;exit]` конец команды ([Windows Terminal](https://learn.microsoft.com/en-us/windows/terminal/tutorials/shell-integration))      |
| OSC 633   | `A B C D`, `E;<command>[;nonce]`, `P;Cwd=…`; escaping `\\` и `\xAB` ([VS Code](https://code.visualstudio.com/docs/terminal/shell-integration))                                             |
| OSC 1337  | `CurrentDir=<path>`, `RemoteHost=user@fqdn`, `SetMark` ([iTerm2](https://iterm2.com/documentation-escape-codes.html))                                                                      |
| OSC 9;9   | `ESC ] 9 ; 9 ; <Windows path> ST`, иногда в кавычках; не путать с `9;4` (progress) и `9;text` (уведомление)                                                                                |

Читать нужно все пять, а выпускать самим достаточно OSC 7 и OSC 133, плюс OSC 9;9 под Windows Terminal. OSC 7 кодируют по-разному, поэтому decoder должен быть терпимым (вывод): принимать пустой host, `localhost` или имя своей машины; percent-decode выполнять в байты (`OsString::from_vec`), не требуя UTF-8; некорректные `%xx` оставлять как есть; на Windows превращать `/C:/x` в `C:/x`; склеивать обратно хвост, разрезанный по `;`; проверять абсолютность, отсутствие NUL и `is_dir()`.

**Путь из OSC — недоверенный ввод**: любая программа может напечатать свой OSC 7 ([VTE#2499](https://gitlab.gnome.org/GNOME/vte/-/issues/2499), виден только заголовок). По нему можно перейти в каталог, но не выполнять разрушающие операции без подтверждения. Чужой host означает remote-каталог, `chdir` не нужен; UNC-пути по default игнорировать.

### Разбор в своём процессе

Самый независимый способ — пропускать тот же поток через отдельный `vte::Parser` с `Perform::osc_dispatch`, либо брать `vt100::Callbacks::unhandled_osc`, которому доступна позиция cursor в момент marker ([vt100](https://docs.rs/vt100/latest/vt100/trait.Callbacks.html)). `alacritty_terminal` cwd и OSC 133 наружу не отдаёт ([term/mod.rs](https://raw.githubusercontent.com/alacritty/alacritty/master/alacritty_terminal/src/term/mod.rs), прочитана большая часть файла); `wezterm-escape-parser` даёт типизированные варианты ([osc.rs](https://raw.githubusercontent.com/wezterm/wezterm/main/wezterm-escape-parser/src/osc.rs)). Если emulator свой, достаточно тех же веток в его OSC dispatcher. Схема ниже **не компилировалась**:

```rust
fn osc_dispatch(&mut self, p: &[&[u8]], _bell: bool) {
    match p {
        [b"7", rest @ ..] if !rest.is_empty() => self.cwd_url(&rest.join(&b';')),
        [b"133" | b"633", kind, rest @ ..] if matches!(*kind, b"A" | b"B" | b"C" | b"D") => {
            self.mark(kind, rest.first().copied())
        }
        [b"633", b"P", kv, ..] if kv.starts_with(b"Cwd=") => self.cwd_vscode(&kv[4..]),
        [b"1337", kv, ..] if kv.starts_with(b"CurrentDir=") => self.cwd_raw(&kv[11..]),
        [b"9", b"9", rest @ ..] if !rest.is_empty() => self.cwd_windows(&rest.join(&b';')),
        _ => {}
    }
}
```

Без OSC остаётся cwd процесса: `/proc/<pid>/cwd` в Linux ([man7](https://www.man7.org/linux/man-pages/man5/proc_pid_cwd.5.html)), `proc_pidinfo(pid, PROC_PIDVNODEPATHINFO, …)` в macOS ([libproc](https://docs.rs/crate/libproc/0.12.0/source/src/libproc/proc_pid.rs)); на network FS этот вызов лучше делать вне render loop. `MasterPty::process_group_leader()` в portable-pty 0.9.0 (это `tcgetpgrp`) показывает, ждёт ли shell ввода ([docs](https://docs.rs/portable-pty/latest/portable_pty/trait.MasterPty.html), [unix.rs](https://docs.rs/crate/portable-pty/latest/source/src/unix.rs)). Process cwd даёт физический путь, `$PWD` в OSC 7 — логический (на macOS `/tmp` и `/private/tmp`), сравнивать нужно по canonical path или dev+inode. В обратную сторону `cd -- '<quoted>'` отправляется только после `133;B`, при пустой строке ввода и когда foreground — сам shell (вывод).

Есть и вторая обязанность (вывод). Дочерние программы будут спрашивать уже ваш emulator, и без ответа такие, как yazi, ждут timeout. Отвечайте на DA1, DA2, XTVERSION, DECRQM и DSR, объявляя только реализованное; на `CSI ? u` — только если кодируете kitty-клавиши сами. Переменные внешнего терминала (`TERM_PROGRAM`, `KITTY_WINDOW_ID`, `WEZTERM_PANE`) стоит заменить или убрать, иначе программа внутри отправит протокол, которого embedded emulator не понимает.

### Подключение без правки dotfiles

| Shell            | Запуск                                                                                      | Источник приёма                                                                                                                                                    |
| ---------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| zsh              | временный `ZDOTDIR`, чей `.zshenv` восстанавливает прежний                                  | [kitty](https://sw.kovidgoyal.net/kitty/shell-integration/), [Ghostty](https://raw.githubusercontent.com/ghostty-org/ghostty/main/src/shell-integration/README.md) |
| bash             | `bash --rcfile $RT/rc -i`, script сам читает обычные startup files; login эмулируется им же | [VS Code](https://raw.githubusercontent.com/microsoft/vscode/main/src/vs/platform/terminal/node/terminalEnvironment.ts) использует `--init-file`                   |
| fish ≥ 4.0       | ничего: OSC 133 и OSC 7 выдаёт сам                                                          | [relnotes](https://fishshell.com/docs/current/relnotes.html)                                                                                                       |
| fish < 4.0       | `fish -C 'source "$RT/fm.fish"'`                                                            | [VS Code](https://raw.githubusercontent.com/microsoft/vscode/main/src/vs/platform/terminal/node/terminalEnvironment.ts) использует `--init-command`                |
| pwsh             | `pwsh -NoLogo -NoExit -Command ". '$RT/fm.ps1'"`                                            | там же                                                                                                                                                             |
| nushell          | обычно ничего; при нужде `NU_VENDOR_AUTOLOAD_DIR`                                           | [book](https://www.nushell.sh/book/configuration.html)                                                                                                             |
| sh, dash, прочие | не подключать, использовать process cwd                                                     | вывод                                                                                                                                                              |

`.zshenv` во временном каталоге (**не выполнялся**):

```zsh
if [[ -n ${FM_ORIG_ZDOTDIR+X} ]]; then export ZDOTDIR=$FM_ORIG_ZDOTDIR; unset FM_ORIG_ZDOTDIR
else unset ZDOTDIR; fi
[[ -r ${ZDOTDIR:-$HOME}/.zshenv ]] && source ${ZDOTDIR:-$HOME}/.zshenv
[[ -o interactive ]] && source /absolute/path/fm.zsh
```

Прототип hooks для bash исследователь проверил на 3.2.57 и 5.3.20, для zsh — на 5.9 (без настоящего терминала и ZLE). Здесь префикс функций переименован; после этого при подготовке отчёта проверен синтаксис (`/bin/bash`, zsh) и вызван `__fm_precmd` в `/bin/bash` и zsh без терминала: OSC 7 и `133;D;1` выводятся как задумано. Prompt-темы, bash-preexec и multiline-ввод не проверялись вовсе.

```bash
# fm.bash
__fm_enc() { local LC_ALL=C s="$1" o= c n i
  for ((i=0;i<${#s};i++)); do c=${s:i:1}
    case $c in [a-zA-Z0-9/._~-]) o+=$c;;
      *) printf -v n %d "'$c"; printf -v c '%%%02X' $((n & 255)); o+=$c;; esac   # &255: bash 3.2 даёт отрицательные коды
  done; printf %s "$o"; }
__fm_precmd() {
  local st=$?
  if [[ -n $__fm_ran ]]; then printf '\e]133;D;%s\a' "$st"; elif [[ -n $__fm_started ]]; then printf '\e]133;D\a'; fi
  __fm_ran= __fm_started=1
  printf '\e]7;file://%s%s\a' "$HOSTNAME" "$(__fm_enc "$PWD")"
  [[ $PS1 == *'133;A'* ]] || PS1='\[\e]133;A\a\]'"$PS1"'\[\e]133;B\a\]'
  return $st
}
if ((BASH_VERSINFO[0]*100+BASH_VERSINFO[1] >= 404)); then
  PS0='\e]133;C\a${__fm_dummy[__fm_ran=1]}'"${PS0-}"      # индекс массива ставит flag в текущем shell
  PROMPT_COMMAND="__fm_precmd${PROMPT_COMMAND:+;$PROMPT_COMMAND}"
else
  __fm_preexec() { [[ -n $__fm_armed && -z $COMP_LINE ]] || return 0; __fm_armed=
    [[ $BASH_COMMAND == __fm_precmd ]] && return 0; __fm_ran=1; printf '\e]133;C\a'; }
  trap '__fm_preexec' DEBUG
  PROMPT_COMMAND="__fm_precmd${PROMPT_COMMAND:+;$PROMPT_COMMAND};__fm_armed=1"
fi
```

Ограничения: `PROMPT_COMMAND`-массив (bash 5.1+) здесь обрабатывается как строка, а ветка для 3.2 затирает чужой DEBUG trap.

```zsh
# fm.zsh
__fm_enc() { emulate -L zsh; setopt no_multibyte; local LC_ALL=C s=$1 o= c h i
  for ((i=1;i<=${#s};i++)); do c=$s[i]
    case $c in ([a-zA-Z0-9/._~-]) o+=$c;; (*) printf -v h '%%%02X' $(( #c & 255 )); o+=$h;; esac
  done; print -rn -- $o }
__fm_precmd() {
  local st=$?
  if [[ -n $__fm_ran ]]; then print -n "\e]133;D;$st\a"; elif [[ -n $__fm_started ]]; then print -n "\e]133;D\a"; fi
  __fm_ran= __fm_started=1
  print -n "\e]7;file://${HOST}$(__fm_enc "$PWD")\a"
  [[ $PS1 == *'133;A'* ]] || PS1=$'%{\e]133;A\a%}'"$PS1"$'%{\e]133;B\a%}'
}
__fm_preexec() { __fm_ran=1; print -n "\e]133;C\a" }
autoload -Uz add-zsh-hook
add-zsh-hook precmd __fm_precmd
add-zsh-hook preexec __fm_preexec
```

fish младше 4.0 (**не выполнялся**):

```fish
if status is-interactive; and test (string split . -- $version)[1] -lt 4
    function __fm_prompt --on-event fish_prompt
        printf '\e]7;file://%s%s\a' $hostname (string escape --style=url -- $PWD)
    end
    function __fm_preexec --on-event fish_preexec; printf '\e]133;C\a'; end
    function __fm_postexec --on-event fish_postexec; printf '\e]133;D;%s\a' $status; end
    functions -c fish_prompt __fm_orig_prompt
    function fish_prompt
        printf '\e]133;A\a'; __fm_orig_prompt; printf '\e]133;B\a'
    end
end
```

PowerShell (**не выполнялся**; `[char]27` вместо `` `e `` ради Windows PowerShell 5):

```powershell
$Global:__fmPrompt = $function:prompt
$Global:__fmLast = -1
function Global:prompt {
  $ok = $?; $code = $global:LASTEXITCODE
  $e = [char]27; $b = [char]7; $out = ''
  $h = Get-History -Count 1
  if ($Global:__fmLast -ne -1) {
    if ($h.Id -eq $Global:__fmLast) { $out += "$e]133;D$b" }
    else { $c = if ($ok) {0} elseif ($code) {$code} else {1}; $out += "$e]133;D;$c$b" }
  }
  $Global:__fmLast = if ($h) { $h.Id } else { 0 }
  $loc = $executionContext.SessionState.Path.CurrentLocation
  $out += "$e]133;A$b"
  if ($loc.Provider.Name -eq 'FileSystem') {
    $p = $loc.ProviderPath
    $u = [Uri]::EscapeDataString($p.Replace('\','/')).Replace('%2F','/').Replace('%3A',':')
    if (-not $u.StartsWith('/')) { $u = "/$u" }
    $out += "$e]7;file://$([Environment]::MachineName)$u$b"
    if ($env:OS -eq 'Windows_NT') { $out += "$e]9;9;`"$p`"$b" }
  }
  $global:LASTEXITCODE = $code
  $out + (& $Global:__fmPrompt) + "$e]133;B$b"
}
if (Get-Module PSReadLine) {
  $Global:__fmRead = $function:PSConsoleHostReadLine
  function Global:PSConsoleHostReadLine {
    $line = & $Global:__fmRead
    [Console]::Write("$([char]27)]133;C$([char]7)")
    $line
  }
}
```

nushell выдаёт всё сам при нынешних defaults ([shell_integration.rs](https://docs.rs/crate/nu-protocol/latest/source/src/config/shell_integration.rs)); если настройки выключены (**не выполнялось**):

```nu
$env.config.shell_integration.osc7 = true
$env.config.shell_integration.osc133 = true
$env.config.shell_integration.osc633 = false   # чтобы не получать два набора markers
$env.config.shell_integration.osc9_9 = ($nu.os-info.name == "windows")
```

Если у пользователя уже есть своя shell integration, markers придут дважды, поэтому повторные `A` и `C` parser должен считать безвредными. Конфликт возможен и в другую сторону: Midnight Commander годами разбирается с зависаниями и стартом по 10 с из-за того, что `precmd` и startup files пользователя сбивают инициализацию subshell ([mc#4625](https://github.com/MidnightCommander/mc/issues/4625), [mc#4789](https://github.com/MidnightCommander/mc/issues/4789)). UI не должен ждать shell при старте.

## cd-on-exit: путь через файл, без eval

Дочерний процесс не меняет cwd родителя, поэтому все инструменты используют wrapper function. Лучший вариант — флаг `--cwd-file=PATH`, куда программа пишет сырые байты пути без newline, как в [yazi](https://raw.githubusercontent.com/yazi-rs/yazi-rs.github.io/main/docs/quick-start.md). lf печатает каталог в stdout ([lfcd.sh](https://raw.githubusercontent.com/gokcehan/lf/master/etc/lfcd.sh)), но тогда TUI обязан рисовать в `/dev/tty`, а `$(…)` срезает завершающие newline. nnn делает `source` временного файла ([quitcd](https://raw.githubusercontent.com/jarun/nnn/master/misc/quitcd/quitcd.bash_sh_zsh)), broot — `eval` ([bash.rs](https://raw.githubusercontent.com/Canop/broot/main/src/shell_install/bash.rs)); оба приёма требуют безупречного quoting. Wrappers удобно выдавать командой `fm init <shell>`. Все четыре ниже и вариант для nushell **не выполнялись**.

bash и zsh:

```bash
fm() {
  local tmp cwd= rc
  tmp="$(mktemp "${TMPDIR:-/tmp}/fm-cwd.XXXXXX")" || return
  command fm --cwd-file="$tmp" "$@"; rc=$?
  IFS= read -r -d '' cwd < "$tmp" || true   # без NUL read вернёт 1, но переменная заполнена
  command rm -f -- "$tmp"
  [ -n "$cwd" ] && [ "$cwd" != "$PWD" ] && [ -d "$cwd" ] && builtin cd -- "$cwd"
  return $rc
}
```

fish:

```fish
function fm
    set -l tmp (mktemp -t fm-cwd.XXXXXX); or return
    command fm --cwd-file="$tmp" $argv
    set -l rc $status
    set -l cwd
    if read -z cwd < "$tmp"; and test -n "$cwd"; and test "$cwd" != "$PWD"; and test -d "$cwd"
        builtin cd -- "$cwd"
    end
    command rm -f -- "$tmp"
    return $rc
end
```

PowerShell:

```powershell
function fm {
  $tmp = [IO.Path]::GetTempFileName()
  try {
    & (Get-Command fm -CommandType Application | Select-Object -First 1) "--cwd-file=$tmp" @args
    $cwd = [IO.File]::ReadAllText($tmp)
    if ($cwd -and (Test-Path -LiteralPath $cwd -PathType Container)) { Set-Location -LiteralPath $cwd }
  } finally { Remove-Item -LiteralPath $tmp -ErrorAction SilentlyContinue }
}
```

nushell:

```nu
def --env --wrapped fm [...args] {
  let tmp = (mktemp -t "fm-cwd.XXXXXX")
  ^fm $"--cwd-file=($tmp)" ...$args
  let cwd = (open --raw $tmp | decode utf-8)
  if $cwd != "" and $cwd != $env.PWD and ($cwd | path type) == "dir" { cd $cwd }
  rm -fp $tmp
}
```

Программа пишет файл только по команде «выйти с переходом», при отмене оставляет пустым; yazi разделяет это на `q` и `Q`. Вложенный запуск из embedded shell стоит пресекать переменной вроде `FM_LEVEL` (аналог `NNNLVL`).

## Чужой опыт: где пользователи жалуются

Выборка issues не заменяет опроса, но повторяющиеся сюжеты видны.

| Проект             | Что сделано удачно                                                                                                                                                                                                                              | На что жалуются                                                                                                                                                                                                       |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| yazi (v26.9.1)     | пакет запросов с DA1 в конце; tmux по XTVERSION; placeholders; DDS через socket и `ya emit`, `$YAZI_ID` в subshell ([probe.rs](https://github.com/sxyazi/yazi/blob/main/yazi-emulator/src/probe.rs), [DDS](https://yazi-rs.github.io/docs/dds)) | «Terminal response timeout»: в одном случае виноват bind `M-[` в tmux ([#3630](https://github.com/sxyazi/yazi/issues/3630)); пустой список из-за бага tmux 3.7a ([#4097](https://github.com/sxyazi/yazi/issues/4097)) |
| lf (r42)           | `-remote` через один socket, hook `on-cd`, внешний previewer ([doc.md](https://github.com/gokcehan/lf/blob/master/doc.md))                                                                                                                      | `cleaner` не вызывается при смене картинок ([#1845](https://github.com/gokcehan/lf/issues/1845))                                                                                                                      |
| nnn (v5.3)         | preview в отдельной pane через `NNN_FIFO`: tmux, kitty, wezterm, iTerm, Windows Terminal, zellij ([preview-tui](https://github.com/jarun/nnn/blob/master/plugins/preview-tui))                                                                  | «size missing» на tmux 3.4 ([#1848](https://github.com/jarun/nnn/issues/1848))                                                                                                                                        |
| ranger             | явная ошибка «allow-passthrough is not set in Tmux!» ([img_display.py](https://github.com/ranger/ranger/blob/master/ranger/ext/img_display.py))                                                                                                 | мигание w3m с 2013 года ([#86](https://github.com/ranger/ranger/issues/86)), preview в tmux ([#539](https://github.com/ranger/ranger/issues/539))                                                                     |
| broot (v1.63.0)    | placeholders и passthrough с учётом вложенности ([image_renderer.rs](https://github.com/Canop/broot/blob/main/src/kitty/image_renderer.rs))                                                                                                     | поздний OSC 11 в строке ввода ([#854](https://github.com/Canop/broot/issues/854)); `br` в nushell и PowerShell ([#656](https://github.com/Canop/broot/issues/656))                                                    |
| vifm (v0.14.5)     | `:screen` открывает программы в windows и splits; `%pc` очищает preview; `--choose-dir` ([man](https://github.com/vifm/vifm/blob/master/data/man/vifm.1))                                                                                       | мигание preview ([#180](https://github.com/vifm/vifm/issues/180))                                                                                                                                                     |
| Midnight Commander | постоянный subshell, cwd по отдельному pipe, `kill -STOP $$` ([common.c](https://github.com/MidnightCommander/mc/blob/master/src/subshell/common.c))                                                                                            | 10-секундный старт, зависания ([#4071](https://github.com/MidnightCommander/mc/issues/4071))                                                                                                                          |
| far2l (v_2.9.1)    | собственный handshake `ESC _far2l1 ESC \` с `ESC[5n` как замыкающим; clipboard и картинки по SSH ([TTYCaps.cpp](https://github.com/elfmz/far2l/blob/master/WinPort/src/Backend/TTY/TTYCaps.cpp))                                                | «рассыпающийся» интерфейс в screen и tmux ([#1342](https://github.com/elfmz/far2l/issues/1342))                                                                                                                       |
| helix              | DA1 в конце, timeout 100 ms; clipboard через tmux ([termina.rs](https://github.com/helix-editor/helix/blob/master/helix-tui/src/backend/termina.rs))                                                                                            | по SSH выбирается pbcopy вместо OSC 52 ([#11050](https://github.com/helix-editor/helix/issues/11050))                                                                                                                 |
| neovim             | `:checkhealth` проверяет `escape-time`, `focus-events`, RGB ([health.lua](https://github.com/neovim/neovim/blob/master/runtime/lua/vim/health/health.lua))                                                                                      | paste в tmux читается через `refresh-client -l && sleep 0.05` ([clipboard.vim](https://github.com/neovim/neovim/blob/master/runtime/autoload/provider/clipboard.vim)) — приём, который копировать не стоит            |
| fzf (v0.76.0)      | popup и floating pane с проверкой возможностей и передачей exit status                                                                                                                                                                          | терялись kitty placeholders в popup, исправлено ([#4972](https://github.com/junegunn/fzf/issues/4972))                                                                                                                |
| lazygit (v0.68.0)  | `LAZYGIT_NEW_DIR_FILE` для cd-on-exit                                                                                                                                                                                                           | нет встроенного OSC 52 для headless SSH ([#5724](https://github.com/jesseduffield/lazygit/issues/5724))                                                                                                               |

Общий урок: надёжно работают простые контракты (файл с cwd, socket или CLI, split у multiplexer), а ломается неявное — сроки опроса, синхронизация с чужим shell, графика через посредника. Yazi сам выполняет `tmux set -p allow-passthrough all ; set -s input-buffer-size 104857600`; это удобно, но вторая option относится ко всему server, поэтому такие изменения лучше делать только с согласия пользователя.

## Что не подтверждено и где источники расходятся

| Вопрос                                                                                    | Состояние                                                                                                                                              |
| ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Разбор `CSI 27;…~` в crossterm 0.29                                                       | заметки расходились; **разрешено** по исходнику crate: не разбирается                                                                                  |
| crossterm новее 0.29                                                                      | выпущенной версии выше не видно; API releases показывал запись 0.28.1 с датой 2026-12-24                                                               |
| Fallback `CSI > 4 ; 2 m` вне tmux                                                         | общий совет «включать без ответа на `?u`» опасен с 0.29: xterm-формат теряется. Рекомендация отчёта — не включать, если формат `csi-u` не гарантирован |
| Конец prompt OSC 133 в fish                                                               | 4.3.0 по relnotes, 4.3.3 по другой выдаче                                                                                                              |
| Mode 2027 по default в Ghostty, WezTerm, foot                                             | источники противоречат друг другу                                                                                                                      |
| Спецификации OSC 133 и OSC 7                                                              | нормативный текст OSC 133 не получен; единой спецификации OSC 7 не найдено                                                                             |
| tmux 3.8b                                                                                 | раздел в CHANGES есть, release нет                                                                                                                     |
| `display-popup` в 3.9                                                                     | поведение modal floating pane не проверено                                                                                                             |
| XTVERSION через mosh и screen                                                             | не проверялось                                                                                                                                         |
| Passthrough в popup                                                                       | работает с 3.6 по [fzf#4972](https://github.com/junegunn/fzf/issues/4972); ответы на запросы через passthrough не гарантированы                        |
| Лимиты OSC 52 у терминалов; падение iTerm2 от `load-buffer -w` по SSH                     | только вторичные источники ([opencode](https://github.com/anomalyco/opencode/issues/25253))                                                            |
| `-CC` в WezTerm и Ghostty                                                                 | по вторичному источнику полной поддержки нет ([HN](https://hn.svelte.dev/item/44754492))                                                               |
| GNU screen 5.0.4                                                                          | 1004, 2026, OSC 8 и лимит DCS не проверены; поведение описано по 4.9.1                                                                                 |
| Zellij: flags kitty keyboard                                                              | «только disambiguate» — по пересказу release-новости 0.41                                                                                              |
| Ячейки таблицы (✔), (✘), ?                                                                | требуют проверки на реальных терминалах; часть кодовых фактов получена пересказом страниц                                                              |
| ConPTY                                                                                    | только сторонние issues и открытый PR                                                                                                                  |
| `TERM_PROGRAM` у WezTerm и iTerm2, `ITERM_SESSION_ID`, `ALACRITTY_WINDOW_ID`, `TERM=foot` | источником не подтверждены                                                                                                                             |

## Практические выводы для файлового менеджера

### Порядок реализации

| Приоритет | Что сделать                                                                                                                           | Почему сначала                                            |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| 1         | Единое восстановление терминала (обычный выход, panic, запуск внешней программы); `Press`/`Repeat`; bracketed paste; кадр в mode 2026 | дёшево, не требует опроса, убирает самые заметные поломки |
| 2         | Свой probe с DA1 в конце до event reader и фильтр поздних ответов                                                                     | на нём держатся клавиатура, графика и цвет                |
| 3         | `--cwd-file` и `fm init <shell>`                                                                                                      | самая ожидаемая функция, не зависит от терминала          |
| 4         | Embedded shell: разбор OSC 7/133/633/1337/9;9, fallback на process cwd, ответы на запросы дочерних программ, injection                | синхронизация панели и shell без гонок                    |
| 5         | Clipboard: `tmux load-buffer -w -` → системный → OSC 52                                                                               | на tmux с default config простой OSC 52 не работает       |
| 6         | Клавиатура: kitty flags по ответу `?u`; в tmux — `CSI > 4 ; 2 m` только при `csi-u`                                                   | иначе клавиши теряются                                    |
| 7         | tmux и Zellij: редактор и preview в соседней pane, popup                                                                              | ценно, но нужно не всем                                   |
| 8         | Графика: kitty placeholders → sixel → half-blocks                                                                                     | самый хрупкий слой                                        |
| 9         | Команда `doctor`; notifications (OSC 9/777/99); OSC 8                                                                                 | диагностика заранее объясняет жалобы                      |

### Порядок определения возможностей

Сначала явные настройки и флаги пользователя. Затем TTY и `TERM`. Затем multiplexer по `TMUX` (с проверочным `display-message`), `ZELLIJ`, `STY`. Затем probe: `CSI ? u`, XTVERSION, DECRQM, размеры, OSC 11, графика, DA1. XTVERSION с `tmux` без `$TMUX` означает SSH из tmux. Если `$TMUX` действителен, одним вызовом читаются options: `extended-keys`, `extended-keys-format`, `set-clipboard`, `focus-events`, `allow-passthrough`, `#{client_termfeatures}`, `#{sixel_support}`. Переменные `TERM_PROGRAM`, `KITTY_WINDOW_ID` и подобные — последняя подсказка. Первый кадр не должен ждать того, что нужно только preview.

### Обязательные fallbacks

| Если нет                            | Использовать                                                                                      |
| ----------------------------------- | ------------------------------------------------------------------------------------------------- |
| ответа на `?u`                      | legacy-клавиши; каждое важное действие имеет binding без `Ctrl+I`, `Ctrl+M`, `Shift+Enter`        |
| ответа на DA1                       | defaults по истечении общего срока                                                                |
| `set-clipboard on` и команды `tmux` | OSC 52 плюс passthrough-вариант и подсказка                                                       |
| OSC 52 (VTE, старый screen)         | системный clipboard, в крайнем случае вывод пути на экран                                         |
| `focus-events`                      | не полагаться на `FocusGained`: список файлов обновлять по событиям файловой системы и по клавише |
| графики или passthrough             | half-blocks и явное сообщение причины                                                             |
| multiplexer и remote control        | запуск редактора в той же области с приостановкой TUI                                             |
| `display-popup` (tmux < 3.2)        | `split-window`                                                                                    |
| OSC 7                               | `/proc/<pid>/cwd` или `proc_pidinfo`; на Windows — только OSC                                     |

Главный вывод выходит за пределы tmux. Приложение с embedded PTY находится по обе стороны протокола: снаружи оно спрашивает и терпит молчание, внутри отвечает и не обещает лишнего. Поэтому probe, OSC parser и таблицу capabilities выгодно делать одним модулем с тестами на записанных потоках байтов, а матрицу ручной проверки начинать с tmux 3.4 (ещё 500 ms `escape-time`), 3.6, 3.8a и будущей 3.9, где изображения и popup изменятся сразу.
