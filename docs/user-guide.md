<!-- Purpose: Describes the panels, keys, editor, command line and WSL manager. -->

**English** | [Русский](user-guide.ru.md)

# User guide

FFM is a terminal file manager with two panels, in the tradition of Far Manager and Norton Commander, built with Rust and `ratatui`. It runs on Linux, macOS and Windows.

## Features

- **S3**: select an S3 profile in **Alt+F1** / **Alt+F2** to browse buckets and objects directly in either panel (view, edit, copy, move, mkdir, delete). Requires a build with `--features s3`. See [the S3 tutorial](tutorials/s3.md).
- **Quick search**: **Alt** and a letter jumps to a file; **Backspace** opens the parent directory.
- **Folder shortcuts**: save numbered directories and jump to them (**F9 → Commands → Folder shortcuts**).
- **PostgreSQL TLS**: database connections accept `sslmode` (`disable`, `prefer`, `require`, `verify-full`).
- **KeePass**: F3 views `.kdbx` / `.kbdx`; F4 opens the vault for editing. See [KeePass](kdbx-usage.md).
- **Editor language servers**: background diagnostics, completion, hover and definitions; automatic installation for Java, Python and common web languages. Inspect and edit servers through **F9 → Commands → Language servers (LSP)**. See [setup and shortcuts](editor-lsp.md).
- **System tools**: **F9 → Commands** includes package updates, user and system PATH editors, and action waiting statistics. See [session tools](session-tools.md).

## Keys

| Key                     | Action                                                                                              |
| ----------------------- | --------------------------------------------------------------------------------------------------- |
| **↑/↓**                 | Move up and down in the active panel                                                                |
| **Enter**               | Open the selected directory or file                                                                 |
| **Tab**                 | Switch between the left and right panels                                                            |
| **Insert** or **Space** | Mark or unmark a file and move down                                                                 |
| **F1**                  | Toggle the Help window                                                                              |
| **F2**                  | Open the user command menu                                                                          |
| **F3**                  | View file content (pager; **F4** Text/Hex, **F8** OEM/ANSI, **Shift+F8** encoding, windowed >10 MB) |
| **F4**                  | Edit the file in the built-in editor                                                                |
| **Alt+F4**              | Edit the file with VS Code, `$EDITOR`, or `nano`                                                    |
| **Shift+F4**            | Create a new file                                                                                   |
| **F5**                  | Copy marked or selected files to the other panel                                                    |
| **F6**                  | Move or rename marked or selected files to the other panel                                          |
| **F7**                  | Create a new directory                                                                              |
| **F8**                  | Delete marked or selected files                                                                     |
| **F9**                  | Open the menu bar                                                                                   |
| **F10**                 | Quit the application (or type `quit`)                                                               |
| **F11**                 | Plugin commands: MCP status, NetBox stored sessions                                                 |
| **F12**                 | Switch between panels and console                                                                   |
| **Alt+F1**              | Select a drive or S3 for the left panel                                                             |
| **Alt+F2**              | Select a drive or S3 for the right panel                                                            |
| **Ctrl+U**              | Swap the left and right panel paths                                                                 |
| **Ctrl+O**              | Toggle console mode (hide or show the panels)                                                       |
| **Ctrl+R**              | Refresh the current directory                                                                       |
| **Ctrl+\\**             | Jump to the root directory                                                                          |
| **Alt + Letter**        | Quick search: jump to a file starting with the letter                                               |
| **:**                   | Open the command line                                                                               |

## Built-in editor

Open a file with **F4**. **F2** saves; **Esc** or **F10** closes the editor and asks about unsaved changes.

| Key                               | Action                                                 |
| --------------------------------- | ------------------------------------------------------ |
| **Shift + Arrow keys**            | Start or extend text selection, including across lines |
| **Shift + Home/End**              | Extend the selection to the start or end of the line   |
| **Shift + PageUp/PageDown**       | Extend the selection by a page                         |
| **Ctrl + C / Ctrl + Insert**      | Copy the selected text                                 |
| **Ctrl + V** / **Shift + Insert** | Paste clipboard text, replacing the selection          |

Typing or pressing Enter replaces selected text; Backspace and Delete remove it. Moving without Shift clears the selection. Copy can fall back to the terminal clipboard; paste reads the native clipboard and reports when it is unavailable.

Both the **F3 viewer** and the **F4 editor** highlight `.env`, `.env.local`, `.env.production.local`, `.env.example`, and `*.env` files. Highlighting covers assignment names, values, comments, `export` prefixes, and variable references, including quoted values spanning several lines. It works without Colorer.

![A dotenv file in the editor with part of a line selected](screenshots/editor-dotenv-selection.svg)

See also [editor encodings, selection and Python session replay](editor-and-replay.md).

## Command line

Press `:` to enter command mode. Supported commands:

- `cd <path>`: change the directory in the active panel
- `pwd`: show the active directory
- `sort <name|size|ext|extension>`: change panel sorting
- `bookmark set <0-9>` / `bookmark go <0-9>`: manage bookmarks
- `mark all`: mark all visible entries
- `unmark`: clear all marks
- `help`, `mcp`, `winmsg`, `winperf`: open built-in reports or help
- `start-spooler`: start the local Windows Print Spooler. You can also use **F9 → Commands → Start Print Spooler**. Windows checks your service permissions.
- `sessions`, `sessions import netbox [path]`: NetBox stored sessions, and importing NetBox's `.netbox` export
- `stats`: rank actions by accumulated waiting time in this session
- `wsl`: open the WSL manager on Windows
- `quit` or `exit`: close FFM

Unknown commands fall back to the platform shell in the active panel directory. WSL calls with arguments, such as `wsl --list --verbose`, also use the shell.

## WSL management on Windows

Press **Ctrl+Alt+W**, run **`wsl`**, or choose **F9 → Commands → WSL manager**. Select an installed distribution with the arrow keys.

![WSL manager with a list of distributions and separate platform and package update buttons](screenshots/wsl-manager.svg)

| Key       | Action                                                         |
| --------- | -------------------------------------------------------------- |
| **Enter** | Open the selected distribution's root in the active file panel |
| **F2**    | Refresh the distribution list                                  |
| **F5**    | Update the WSL platform                                        |
| **F6**    | Update packages in the selected distribution                   |
| **Esc**   | Close the manager                                              |

Platform updates and distribution package updates are separate operations. The manager displays busy state and outcomes; while an operation is busy, the list remains navigable and additional operations are disabled. Closing the manager leaves an update running in the background; its result appears in the status line when it finishes while FFM remains open. Quitting FFM ends that reporting and does not guarantee cancellation of the update. Package upgrades support apt-get, dnf, yum, zypper, pacman, and apk. See the [Windows guide](knowledge-base/08-platform-support/windows-behavior.md) for execution details and limits.
