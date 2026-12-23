<!-- Purpose: Explains the Overlay state machine and modal behavior. -->

# 🪟 Overlays and Modals

One of the most important architectural features of FunnyFileManager is the centralized handling of modal overlays.

## 🧩 The Overlay Enum

Instead of many independent `bool` and `Option<T>` fields (`show_help`, `viewer`, `command_line`, `show_drives`, `delete_confirm`, `new_file_input`, and so on), the project uses one enum, `Overlay`, defined in `src/models/overlay.rs` and stored in `App.overlay`.

`ViewMode` (`Panels` or `Console`) is a separate field. `Ctrl+O` hides the panels without opening an overlay, so a dialog can sit over either background.

`CommandLine` owns both the editable text buffer and the fuzzy-completion menu state. Keeping them inside the overlay makes menu visibility and selection part of the same mutually exclusive modal state.

The variant list changes as dialogs are added. Read `src/models/overlay.rs` rather than a copy of it. The groups today are help, the viewer, and the editor; drive selection; file prompts (new file, delete, quit, rename and mkdir, copy, wipe, archive, attributes, apply command, describe); the F9 menu bar and `MenuDialog`; search, history, filter, screens, tasks, and settings dialogs; WSL, the PATH editor, the Language servers dialog, and disk cleanup; the information panel; and, with the `keepass` feature, the vault.

## 👍 Benefits

- Mutual exclusivity is enforced by the type system (only one overlay can be active).
- Pattern matching on the overlay is exhaustive and clear.
- Opening/closing logic is centralized via `app.set_overlay(...)` and `app.close_overlay()`.

## 🪟 Current Overlay Types

- **Viewer** (F3) — full screen, as Far's is: row 0 is a teal status line
  (full path │ `t` │ encoding │ size │ `Col N` │ percent │ clock) and the
  syntax-highlighted file fills every row below. Also renders decoded image
  previews (`Viewer.image`, zoom/pan, `F4` external image editor), and is reused
  by `TokenUsage`, MCP status, and Windows reports (which show title and clock
  on the bar without syntax highlighting).
- **Editor** (F4) — built-in text editor.
- **Help** (F1)
- **CommandLine** (`:`) — modal buffer plus fuzzy command/path dropdown
- **DriveSelection** (Alt+F1 / Alt+F2) — a drive remembers its current
  directory, as in Far: picking the drive a panel is already on opens that
  panel's folder (the active panel's first), not the drive's root. Under the
  rule: the S3 profiles (`default` inserted first), `NetBox` (the stored-sessions
  panel on that side), `FTP connect`, `Connect network drives`, `Jira issues`,
  `MCP services`, `AI assistant`, and `Process list` (the Task list); the dialog
  closes before a row acts, so a row that opens a window of its own keeps it.
- **DeleteConfirm** (F8). It and **WipeConfirm** name the first five targets,
  then `… and N more`, through the shared `ui::dialog::preview_lines`.
- **MaskPrompt** (Gray `+` / Gray `-`). Its keys are
  `popup::mask_prompt::mask_key`, which edits the prompt and answers
  `Editing`, `Accepted(purpose, mask)` or `Cancelled`; the caller applies the
  mask, so any list that selects by a Far mask reuses the same dialog.
- **NewFileInput** (Shift+F4)
- **NamePrompt** (Shift+F6 rename, F7 mkdir, Alt+F6 link)
- **QuitConfirm** (F10)
- **Information** (Ctrl+L)
- **Menu** and **MenuDialog** (F9, and the commands that prompt or list choices).
  A choice list is drawn and hit-tested by `ui::menu_dialog::choices`, which is
  generic over any row that is `AsRef<str>` (`MenuChoice` reads as its label),
  and moved by `popup::menu_dialog::navigate` (PageUp and PageDown move
  `MENU_PAGE` rows); the task list's menus are to reuse both rather than copy
  the geometry. The LSP popup and the vault list move their own cursors.
- **CopyPrompt**, **WipeConfirm**, archive dialogs, **Attributes**, **ApplyCommand**, **Describe**
- **FindFile** (Alt+F7)
- **LspEditor** (F9 → Commands → Language servers, and `lsp`) — full screen like
  the viewer: the server list with the selected server's highlighted detail,
  an F3 view of every server, an edit form with suggestions, and an exit
  question. Its own key bar and its mouse rows are in the
  [parity document](../09-far-manager-compatibility/hotkeys-and-parity.md#-language-servers-dialog).
- **SortModes** (Ctrl+F12)
- **PluginCommands** (F11) — Far's Plugin commands list: MCP status, NetBox's
  stored sessions, the NetBox `.netbox` import
- **SessionEdit** (F4 / Shift+F4 on the sessions panel) — one stored session's
  fields; no password field
- **InputPrompt** and **Question** — the one-line input and the yes/no the
  NetBox panels ask with; each carries its purpose (`InputPurpose`,
  `QuestionPurpose`) and `ops::prompts` is the one match from a purpose to
  its operation
- **McpInstall** (F9 Commands > Install MCP server) — the scope radio, one
  checkbox per AI client, and Register / Cancel
- **SpaceAnalysis** (F9 Commands > Space analysis) — the active folder's entries
  by size, each with its verdict; Enter selects the entry in the panel, Esc
  closes, and nothing is deleted from here
- **OperationFailed** / **ExistingFile** — copy/move/delete error recovery
  (including Windows elevated retry) and destination clash resolution
  (Overwrite / Skip / Keep both / Cancel / Remember)
- **Filter** (`Ctrl+I`), **Duplicates** (`Find duplicate blocks`),
  **UserMenu** (F2), **Associations**, **FolderShortcuts**, **Hotplug**,
  **Settings**, and **Tasks** (`Ctrl+W` full-screen process viewer via
  `ui/tasks.rs`)
- **System / cloud / assistant dialogs** — **TempCleanup**, **TokenUsage**,
  **CloudflareDns**, **Wsl**, **PathEditor**, **Things**, **Jira**,
  **McpServices**, **Ai**, **Remote** (transient credentials / progress), and
  **DiskCleanup** (`:cleanup`)
- **Kdbx** when the `keepass` feature is on
- **Database** (F9 → Commands → Database explorer) — the connections of
  `databases.yaml`, their schemas, tables, columns and rows. State in
  `src/models/database/`, requests run by `src/application/database_jobs.rs` and
  `src/ops/database/`, keys in `src/popup/database.rs`, drawing in
  `src/ui/database/`

`Ctrl+O` is `ViewMode::Console`, not an overlay.

## The hotkey and the F9 row

Alt+F8, Alt+F9, Alt+F10, Alt+F11, Alt+F12, Ctrl+I, F12, and Ctrl+W call the same
`ops/menu` operation as the F9 row of that name: a `MenuDialog` prompt or
choice list (including `Screens` from F12), the active `Filter` (`Ctrl+I`) or
`Tasks` (`Ctrl+W`) dialog, or `ops::videomode::toggle`, which asks the terminal
to resize and reports the height it got in the status bar. Alt+F7 opens the Find
file dialog; its containing-text field is part of the search.

Only the older legacy placeholder variants (`CommandHistory`, `FindFolder`,
`ViewHistory`, `FolderHistory`, `Screens`) still draw "Coming in this release"
(`src/ui/stub.rs`) if constructed directly; their hotkeys route through
`MenuDialog`, and `Filter` and `Tasks` have dedicated renderers in
`src/ui/filter.rs` and `src/ui/tasks.rs`.

## Implementation locations

- State: `src/models/overlay.rs`. Accessors such as `get_viewer` live in `src/models/app_overlay.rs`.
- Input: `src/popup.rs` → `process_popup_input` (re-exported via `src/handlers.rs` for compatibility).
- Effects: `src/ops/`.
- Opening from the main view: `src/application/dispatch.rs`. `src/lib.rs` re-exports `run_app`; it does not route keys.
- Rendering: `src/ui/` children, routed from `src/ui/overlays.rs`. The viewer delegates to `src/ui/viewer.rs`. Highlighted text shared with the editor lives in `src/ui/code.rs`.
- The Language servers dialog follows the pattern end to end: state in
  `src/models/lsp_editor.rs` (with `form.rs` and `problems.rs`), effects in
  `src/ops/lsp_editor.rs`, keys in `src/popup/lsp_editor.rs`, mouse buttons in
  `src/application/dispatch/dialog_mouse/button_keys.rs` and form rows in
  `src/application/dispatch/dialog_mouse/rows.rs`, and drawing in
  `src/ui/lsp_editor.rs` (with `list.rs`, `detail.rs` and `form.rs`). The
  form's suggestion list is recorded as `DialogMouse::covered`, so a click on
  it reaches nothing beneath.

Every variant must be reachable from a key or a menu row and have an intentional presentation. A variant that is only constructed in tests is dead weight: it makes `process_popup_input` swallow every key while nothing is painted. There was once a `Search(String)` and a `Bookmarks` variant in exactly that state; both were deleted. Incremental search is `Alt+letter` (quick search); bookmarks are `:bookmark set|go <0-9>`.

While an overlay is active, every key is routed to `process_popup_input` before
main-view action resolution. Unsupported keys remain consumed; they cannot fall
through to panel operations.

## 🧑‍💻 Compatibility Accessors

Helpers such as `get_viewer`, `get_command_line`, and
`get_delete_confirm` project data from the active enum variant. They do not
create parallel modal fields; new modal state still belongs in `Overlay`.
