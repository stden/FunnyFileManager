# Viewing images

[Русская версия](image-viewer.ru.md)

Select a PNG, JPEG, GIF, WebP or BMP image (`.png`, `.jpg`, `.jpeg`, `.gif`,
`.webp`, `.bmp`) and press **F3** to view it without leaving FFM. An animated
GIF or WebP shows its first frame. The viewer applies EXIF orientation metadata
and enforces decode bounds (`32 MiB` compressed file, `16M` pixels, `16,384 px` per axis,
`128 MiB` decoded pixels). It shows the image's format, dimensions, size and
zoom. Use `+`/`=` and `-` to change zoom (`1x..=8x`), `0` to reset zoom/pan, the
arrow keys to pan a magnified image (`64 px` per step), `F4` on an image to open
the OS image editor, and `Esc`, `F3`, or `F10` to close.

## Moving between images

At `1x` the arrow keys show the next and the previous image of the active panel,
in the panel's order; `PgDn` and `PgUp` do so at any zoom. The first and the last
image stay on screen. The panel's cursor follows, so closing the viewer returns
to the image seen last.

`Enter` opens a gallery: thumbnails of the same images. The arrow keys, `PgUp`,
`PgDn`, `Home` and `End` choose one, `Enter` views it, and `Esc` returns to the
image shown before. The top line names the chosen file and its number. A red
tile is a file that cannot be decoded. Only the thumbnails on screen are loaded,
in the background, four at a time.

The next and the previous image are decoded ahead, and the last few stay in
memory while the viewer is open (up to `160 MiB` of pixels).

An image opened from outside the active panel, for example from the view
history, has no neighbours, and `Enter` closes it.

## Quick view

**Ctrl+Q** turns the other panel into a quick view. It follows the selected
file and shows an image preview and its details. Image loading and preparation
run in the background; an old result is discarded if the selection changes.
Press Ctrl+Q again to restore the file panel.

## Image protocols

FFM draws an image with the terminal's graphics protocol when it recognizes
one, and with coloured terminal cells (half-blocks) otherwise. The cells work
in any terminal at a lower resolution. Files that cannot be decoded show an
explanation; to open a file with its associated application, close the viewer
and press Enter on the file.

The protocol is chosen by **Options → Image protocol** (`auto` by default; use
**Save setup** to keep it) or by the `FFM_IMAGE_PROTOCOL` environment variable,
which wins over the setting:

| Value        | Draws with                                                                 |
| ------------ | -------------------------------------------------------------------------- |
| `auto`       | The protocol detected for the terminal                                     |
| `halfblocks` | Coloured terminal cells                                                    |
| `kitty`      | Kitty graphics protocol with Unicode placeholders (kitty, Ghostty)         |
| `iterm2`     | iTerm2 inline images (iTerm2, WezTerm, VS Code with images enabled)        |
| `sixel`      | Sixel (foot, xterm with sixel enabled, Windows Terminal 1.22+, and others) |

An unknown value of the variable selects half-blocks. A replayed session always
uses half-blocks.

```sh
FFM_IMAGE_PROTOCOL=sixel ffm
```

In PowerShell, set `$env:FFM_IMAGE_PROTOCOL = 'sixel'` before running `ffm`.

## Automatic detection

`auto` reads environment variables only; it sends the terminal no query. The
first matching row decides:

| Environment                                                   | Protocol    |
| ------------------------------------------------------------- | ----------- |
| `TMUX`, `STY`, `ZELLIJ`, or `TERM` starting `tmux` / `screen` | half-blocks |
| `TERM` is `xterm-kitty` or `xterm-ghostty`                    | kitty       |
| `TERM` is `foot` or `foot-extra`                              | sixel       |
| `TERM_PROGRAM` is `ghostty`                                   | kitty       |
| `TERM_PROGRAM` is `WezTerm` or `iTerm.app`                    | iterm2      |
| Any other `TERM_PROGRAM` (VS Code, Apple Terminal, …)         | half-blocks |
| `LC_TERMINAL` is `iTerm2`                                     | iterm2      |
| `SSH_TTY` (and nothing above matched)                         | half-blocks |
| `WEZTERM_EXECUTABLE` or `ITERM_SESSION_ID`                    | iterm2      |
| `KITTY_WINDOW_ID` or `GHOSTTY_RESOURCES_DIR`                  | kitty       |
| Anything else, including Windows Terminal (`WT_SESSION`)      | half-blocks |

Sixel is only picked automatically when the terminal reports its size in pixels.
Windows Terminal, xterm and Konsole are not detected, because the environment
does not say whether they can show images: name the protocol for them.

Inside tmux, screen and zellij, graphics need a passthrough that FFM does not
switch on for you, so `auto` uses half-blocks there. Over SSH, only `TERM`,
`TERM_PROGRAM` and `LC_TERMINAL` are trusted, as far as the connection carries
them.

## Images in VS Code Terminal

VS Code's integrated terminal supports images when its image setting and GPU
acceleration are enabled. For a supported version, set these in VS Code's
`settings.json`:

```json
{
  "terminal.integrated.enableImages": true,
  "terminal.integrated.gpuAcceleration": "auto"
}
```

On Windows, VS Code may also need `terminal.integrated.windowsUseConptyDll`.
`auto` keeps half-blocks in VS Code, because it cannot see these settings, so
select the iTerm2 protocol: `FFM_IMAGE_PROTOCOL=iterm2 ffm`, or set it in the
Options menu. This does not change VS Code's settings. Terminal configuration
and support can differ over SSH, tmux, and Windows.
