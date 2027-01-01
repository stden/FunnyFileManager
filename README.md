<!-- Purpose: Introduces FunnyFileManager and the main setup, build, and usage paths. -->

**English** | [Русский](README.ru.md)

# FunnyFileManager (ffm)

[Команды FFM и настройка SEO](docs/ffm-tools.md) · [Торренты и профилирование](docs/torrents.md)

Far Manager interface implementation in Rust 🦀

A dual-panel terminal file manager in the style of Far Manager, written in Rust, with a separate MCP server for AI agents.

[![CI](../../actions/workflows/tests.yml/badge.svg)](../../actions/workflows/tests.yml)
[![Lint](../../actions/workflows/lint.yml/badge.svg)](../../actions/workflows/lint.yml)
[![Rust 1.100.1](https://img.shields.io/badge/rust-1.100.1-informational)](rust-toolchain.toml)

[Install](#install) · [Keys](#keys) · [MCP server](#mcp-server) · [Numbers](#numbers) · [Limitations](#limitations) · [Documentation](#documentation)

![Two file panels: a project folder with two marked files on the left, its src folder on the right, the function key bar below](docs/screenshots/panels.svg)

## What it does

- Two independent panels with copy, move, rename, delete and folder creation between them. A copy that would overwrite a file asks first.
- A built-in viewer (text and hex, encoding switching, PNG and JPEG images) and editor with syntax highlighting and language server support.
- NetBox stored sessions for SFTP and FTP panels, PostgreSQL and SQLite explorer, KeePass `.kdbx` vaults, WSL management on Windows.
- S3 buckets and objects in either panel, in builds with the `s3` feature.
- PostgreSQL over TLS: `sslmode` (`disable`, `prefer`, `require`, `verify-full`); `sslrootcert` names a private CA's PEM file for `verify-full`.
- A command line with completion, opened with `:`.
- Colour themes: built-in and user themes under F9 → Options → Colors. See [themes](docs/themes.md).
- A separate MCP server, `ffm-mcp`, with 63 tools.

| Viewer (F3)                                                                                  | Editor (F4)                                                                                                |
| -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| ![A Rust source file in the F3 viewer with syntax highlighting](docs/screenshots/viewer.svg) | ![A dotenv file in the editor with part of a line selected](docs/screenshots/editor-dotenv-selection.svg)  |
| **Menu (F9)**                                                                                | **Copy (F5)**                                                                                              |
| ![The Files menu open over the two panels](docs/screenshots/menu.svg)                        | ![The copy dialog asking where to copy two marked files, with transfer options](docs/screenshots/copy.svg) |

The screenshots are rendered by the program's own interface code from invented data. `sh scripts/screenshots.sh` renders them again.

## Install

FFM is built from source. It needs Rust 1.100.1 (`rust-toolchain.toml` selects it) and a C toolchain; on Linux also the OpenSSL development files, for the SSH library. On macOS OpenSSL is compiled into the program, so the first build takes longer and the result runs on Macs without Homebrew. On x86-64 Linux the repository's Cargo config links with [mold](https://github.com/rui314/mold), so install it too.

```bash
git clone <repository-url>
cd FunnyFileManager
cargo install --path .
ffm
```

To run it without installing:

```bash
cargo build --release
./target/release/ffm
```

S3 support is off by default:

```bash
cargo install --path . --features s3
```

The optional Colorer highlighter is installed with `./ffm.py colorer` (`ffm.cmd colorer` on Windows); see [Colorer](docs/colorer.md).

## Keys

| Key             | Action                    |
| --------------- | ------------------------- |
| **Tab**         | Switch between the panels |
| **Insert**      | Mark a file               |
| **F1**          | Help                      |
| **F3** / **F4** | View / edit               |
| **F5** / **F6** | Copy / move or rename     |
| **F7** / **F8** | Create a folder / delete  |
| **F9**          | Menu bar                  |
| **F10**         | Quit                      |
| **:**           | Command line              |

All keys, the editor, the command line and the WSL manager are described in the [user guide](docs/user-guide.md).

## MCP server

`ffm-mcp` is a separate process that gives an MCP client file operations inside one directory. An example request to an agent: "find duplicate files in this project and tell me how much space they take".

Install it from the repository root:

```bash
cargo install --path mcp
```

Then register it with **F9 → Commands → Install MCP server** in FFM, or add it to the client's configuration by hand:

```json
{
  "mcpServers": {
    "ffm-mcp": {
      "command": "ffm-mcp",
      "env": {
        "FFM_MCP_ROOT": "/path/to/project",
        "FFM_MCP_READONLY": "1"
      }
    }
  }
}
```

What an agent can do depends on the environment of the server:

| Setting                       | Default           | Effect                                                                                               |
| ----------------------------- | ----------------- | ---------------------------------------------------------------------------------------------------- |
| `FFM_MCP_ROOT`                | working directory | Local file tools are confined to this tree                                                           |
| `FFM_MCP_READONLY=1`          | off               | Refuses writes, deletes, moves, permission and bookmark changes, S3 changes and application sessions |
| `FFM_MCP_ALLOW_KDBX=1`        | off               | Enables `kbdx`, which returns vault passwords as plain text                                          |
| `FFM_MCP_ALLOW_APPLICATION=1` | off               | Enables sessions of the full application: shell commands, access outside the root                    |

- **Without `FFM_MCP_READONLY=1` an agent can change and delete files** inside the root, and objects in S3 with your AWS profiles: the root does not limit S3.
- The server asks for no confirmation of its own. Whether you confirm a call is decided by the MCP client.
- The [`.mcp.json`](.mcp.json) in this repository enables both `FFM_MCP_ALLOW_KDBX` and `FFM_MCP_ALLOW_APPLICATION`. Remove them before approving that server unless you want both.

See the [server reference](mcp/MCP.md) and the [client setup guide](docs/tutorials/mcp-clients.md), which also covers the HTTP transport.

## Numbers

| What                                                  | Value                                    | Source                                                                         |
| ----------------------------------------------------- | ---------------------------------------- | ------------------------------------------------------------------------------ |
| Line coverage of production Rust required by CI       | 100 % on Linux and on Windows            | [`tests.yml`](.github/workflows/tests.yml)                                     |
| Test functions in the Rust sources                    | 9 521, of them 440 in `mcp/`             | [count command](#counting-tests)                                               |
| Release binary size limit enforced by CI (Linux)      | `ffm` 25 MiB, `ffm-mcp` 15 MiB           | [`tests.yml`](.github/workflows/tests.yml)                                     |
| Text contrast checked on every screen of the UI suite | at least 4.5:1                           | [UI quality](docs/ui-quality.md)                                               |
| Find in an 8 MiB ASCII file, no match, warm cache     | 2.368 ms (52.883 ms before optimization) | [measurement of October 2026](docs/content-search-performance.md), Rust 1.98.1 |

Redrawing the editor after a cursor movement, whole interface at 120×40 cells in memory, without terminal output:

```mermaid
xychart-beta
    title "Editor redraw after a cursor movement, ms"
    x-axis "Document lines" ["100", "10 000", "100 000"]
    y-axis "ms" 0 --> 2.5
    bar [0.628, 1.02, 2.11]
```

Windows, Rust 1.98.1, optimized bench profile, 2026-09-07, central Criterion estimates from [editor performance](docs/editor-performance.md). Run `cargo bench --bench editor_cursor_bench -- --noplot` to measure your machine.

### Counting tests

```bash
git grep -E '^\s*#\[(tokio::)?test(\(|\])' -- '*.rs' | wc -l
```

The count covers every platform and feature; one test run executes a part of them.

## Limitations

- There are no prebuilt binaries: installing means compiling.
- FFM does not load Far Manager plugins. It follows Far's interface, but not every key and feature; see [hotkeys and parity](docs/knowledge-base/09-far-manager-compatibility/hotkeys-and-parity.md).
- S3 needs a build with `--features s3`, and Colorer highlighting needs the separately installed library.
- The WSL manager and some system tools work only on Windows.
- The image viewer reads PNG and JPEG.

## Documentation

- [User guide](docs/user-guide.md): keys, editor, command line, WSL
- [S3](docs/tutorials/s3.md), [editor language servers](docs/editor-lsp.md), [session tools](docs/session-tools.md), [KeePass](docs/kdbx-usage.md)
- [Architecture](docs/knowledge-base/02-architecture/system-architecture.md) and the [knowledge base](docs/knowledge-base/00-index.md)
- [Changelog](CHANGELOG.md)

## Contributing

Build, checks and commit messages are described in [CONTRIBUTING](CONTRIBUTING.md). Report a vulnerability as described in [SECURITY](SECURITY.md).

## License

[`Cargo.toml`](Cargo.toml) declares the MIT license. The repository has no `LICENSE` file.
