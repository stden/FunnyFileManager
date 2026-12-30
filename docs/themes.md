<!-- Purpose: End-user guide to the colour themes of FFM and the theme file format. -->

# Colour themes

[Русская версия](themes.ru.md)

## Choosing a theme

**F9 → Options → Colors** lists the colours and themes. The choice applies at
once; **Save setup** keeps it for the next session.

- `blue`, `black`, `gray`: Far Manager's scheme with that panel background.
- `dos-navigator`, `norton-commander`, `volkov-commander`,
  `midnight-commander`: schemes after those file managers, in the sixteen ANSI
  colours. The terminal's own palette decides the shades. Apart from the parts
  of `dos-navigator` listed below, they were written from memory, and
  `volkov-commander` uses the same colours as `norton-commander`.
- `light`: for a light background.
- `high-contrast`: black and white with yellow marks.

A theme does not colour the `Ctrl+O` console or the command line.

### Dos Navigator

Compared with the DOS Navigator 1.51 screenshot in the English Wikipedia
(`DOS_Navigator.png`): the panel background, frame, column titles, files,
folders, programs, cursor, active panel path, information row, menu bar and key
bar. The open menu and its selected row, dialogs, input fields, buttons and the
error dialog are not on the screenshot and come from memory.

Where FFM differs:

- Sizes, dates and totals share a slot with the column titles and are yellow.
- Drop-down menus have the yellow hotkey letters of the menu bar.
- The directory tree shares a slot with the information row and is light cyan.
- Archives have no colour of their own.
- The command line keeps FFM's colours.

## Theme files

Put `*.yaml` or `*.yml` files in the `themes` folder beside `settings.yaml`:
`$XDG_CONFIG_HOME/ffm/themes` (by default `~/.config/ffm/themes`), or
`%APPDATA%\ffm\themes` on Windows. The folder is read at start and each time the
Colors list opens.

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

- `name`: 1 to 40 letters, digits, spaces, `-`, `_` or `.`. The names of the
  built-in themes and `blue`, `black`, `gray`, `classic` and `far` are taken.
- `base`: a built-in theme that supplies the slots the file leaves out. The
  default is `far`, the colours of the `blue` setting.
- `colors`: a colour for each slot the file changes.

A colour is an index from 0 to 255, a string `"#rrggbb"` (the quotes are
required, as `#` starts a YAML comment), or one of `black`, `red`, `green`,
`yellow`, `blue`, `magenta`, `cyan`, `gray`, `dark-gray`, `light-red`,
`light-green`, `light-yellow`, `light-blue`, `light-magenta`, `light-cyan`,
`white` and `default` (the terminal's own colour).

A file with a mistake is skipped, and the status line names the file and the
field. If the chosen theme cannot be loaded, the colours of `blue`, `black` or
`gray` are used. A file is at most 16 KiB; at most 64 files are read.

## Slots

| Slot                                     | What it colours                                        |
| ---------------------------------------- | ------------------------------------------------------ |
| `panel_bg`                               | Background of the panels, the editor and the viewer    |
| `panel_text`                             | Sizes, dates, column titles and other text on it       |
| `panel_frame`                            | Frames and column rules                                |
| `panel_file`, `panel_directory`          | Names of files and folders                             |
| `panel_executable`                       | Programs                                               |
| `panel_info`                             | Information row under the list and the directory tree  |
| `panel_hidden`, `panel_ignored`          | Hidden entries and entries Git ignores                 |
| `panel_dirty_repo`                       | A repository with uncommitted changes                  |
| `panel_marked`                           | Marked entries                                         |
| `panel_hotkey`                           | Hotkey letters on the panel background                 |
| `cursor_bg`, `cursor_fg`                 | The row under the cursor                               |
| `cursor_marked`                          | A marked entry under the cursor                        |
| `title_bg`, `title_fg`                   | Path of the active panel                               |
| `menu_bg`, `menu_fg`, `menu_hotkey`      | Top menu and its drop-downs; hotkeys in menus          |
| `popup_bg`, `popup_fg`                   | Lists such as drives and sorting, help and status bars |
| `selected_bg`, `selected_fg`             | The selected row of a menu or list                     |
| `keybar_bg`, `keybar_fg`                 | Labels of the key bar                                  |
| `keybar_number_bg`, `keybar_number_fg`   | Numbers of the key bar                                 |
| `dialog_bg`, `dialog_fg`                 | Dialogs                                                |
| `field_bg`, `field_fg`                   | Input fields                                           |
| `button_bg`, `button_fg`                 | The button that has the focus                          |
| `error_bg`, `error_fg`, `error_hotkey`   | Confirmations that can lose data, and errors           |
| `shadow_bg`, `shadow_fg`                 | Shadow of a dialog                                     |
| `code_text`, `code_keyword`, `code_type` | Code in the editor and the viewer                      |
| `code_string`, `code_number`             | Strings and numbers                                    |
| `code_comment`, `code_tag`, `code_url`   | Comments, markup tags and links                        |

## Terminals

`#rrggbb` colours are shown as written when `COLORTERM` is `truecolor` or
`24bit`, and as the nearest of the 256 colours otherwise. Inside tmux,
`COLORTERM` can come from tmux itself and then says nothing about the terminal
around it.

With a non-empty `NO_COLOR`, no colour is used: the cursor and selected rows are
shown in reverse video, marked entries and input fields underlined.
