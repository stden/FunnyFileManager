<!-- Purpose: Explains how to build, check and submit changes. -->

**English** | [Русский](CONTRIBUTING.ru.md)

# Contributing

## Build

Rust is pinned in `rust-toolchain.toml`. [mise](https://mise.jdx.dev/) selects the toolchain and runs project tasks; it also installs the configured Python and pinned RTK versions. Run from the repository root:

```sh
rtk proxy mise trust
rtk proxy mise install --locked
rtk proxy mise tasks ls
rtk proxy mise run fmt:check
rtk proxy mise run test
rtk proxy mise run build
rtk proxy mise run ci
```

The `ci` task runs the full lint gate, then the feature and BDD test suites. Use `mise.local.toml` for personal settings; Git ignores this file and its lockfile. Review changes to `mise.lock` after you change a tool version.

Plain `cargo build` and `cargo run` use an incremental development profile with unoptimized project code and optimized dependencies. Use `cargo build --release` for the production binary. The MCP package follows the same split; see the [build guide](docs/knowledge-base/04-development-workflow/build-run-test.md).

## Checks

```bash
cargo test                         # Unit and integration tests
./ffm.py lint                      # Format, spelling, Markdown, complexity, duplication, Clippy and coverage
./ffm.py lint self-test            # Script unit tests, then readability limits
./ffm.py coverage                  # Require 100% of production Rust and Python lines
cargo mutants                      # Targeted mutation testing
cargo bench --bench utils_bench    # Criterion benchmarks for basic helpers and models
```

The coverage gate covers all Rust packages, feature configurations and build logic, plus Python tools and their subprocesses. It uses exact line counts and keeps reports under `target/coverage-full`. Install `cargo-llvm-cov`, Rust's `llvm-tools` component and the pinned Python dependency in `requirements-coverage.txt`; run `ffm.py` with that Python interpreter. The [build guide](docs/knowledge-base/04-development-workflow/build-run-test.md) describes the setup and the Windows and native Colorer measurements required in CI.

## What CI requires

The workflows are [`tests.yml`](.github/workflows/tests.yml), [`lint.yml`](.github/workflows/lint.yml) and [`screenshots.yml`](.github/workflows/screenshots.yml).

- 100 % line coverage of production Rust, measured on Linux and on Windows, and of Python scripts. Tests of the scripts are in `scripts/tests/`.
- `./ffm.py lint`: formatting, spelling (`typos`), Markdown tables, complexity, duplication, the Clippy feature matrix and the architecture checks.
- Ruff and mypy for Python, `shellcheck -S warning` for shell scripts, yamllint for YAML, actionlint for workflows.
- `cargo deny` for dependencies, mutation testing of the changed lines, and the release binary size limits.
- No personal data in tracked files: a test rejects e-mail addresses, home directory paths, public IP addresses and strings shaped like keys.
- The screenshots in `docs/screenshots/` match the interface. After a visible change run `sh scripts/screenshots.sh` and commit the result.
- English and Russian documents match: `sh scripts/check_translations.sh`.

## Documentation in two languages

`README`, `CHANGELOG`, `CONTRIBUTING`, `SECURITY` and `docs/user-guide` exist as `X.md` and `X.ru.md`. Change both in one pull request and keep the same headings.

## Commit messages

The format is in [`.gitmessage`](.gitmessage); `git config commit.template .gitmessage` puts it into the editor.

```text
[MARKER] Brief summary (50 characters or less)

[+] Added feature, file or test
[-] Removed code, file or dependency
[!] Refactored, fixed or changed behavior
```

## Architecture

The binary delegates to a thin library facade. Application coordination, state, presentation and filesystem effects have separate owners:

```mermaid
flowchart LR
    Main[main and bootstrap] --> App[application: event loop and dispatch]
    App --> Input[Input routing and typed command DSLs]
    Input --> Commands[Action, EditorCommand, WslCommand and Command]
    Commands --> Interpret[Interpreters for each input context]
    App --> Ops[ops: canonical operations]
    Interpret --> Ops
    Ops --> Adapters[directory, file, shell and optional adapters]
    Ops --> State[models: application state]
    App --> UI[ui: ratatui rendering]
    State -->|entries and cached metadata| UI
```

Active overlays consume keys before main-view action resolution. Panel rendering uses snapshots gathered during loading and refresh; the terminal lifecycle belongs to RAII guards. Existing public entry points and `handlers` compatibility paths remain available. Unit tests live in dedicated files beside their implementation owners, with public API and workflow tests under `tests/`.

Declarative keymaps and command parsing translate input into typed `Action`, `EditorCommand`, `WslCommand` and `Command` values. Their interpreters apply state changes and operations; editor confirmation and search prompts keep input priority.

See the [architecture diagrams](docs/knowledge-base/02-architecture/system-architecture.md), including the runtime, encoding and recording boundaries, the [module map](docs/knowledge-base/02-architecture/module-structure.md) and the [testing strategy](docs/knowledge-base/05-testing/testing-strategy.md).

## Further reading

- [Testing and TDD guide](TESTING_TDD_GUIDE.md) and [Rust checklist](TESTING_CHECKLIST_RUST.md)
- [Repository guidance](docs/best-practices.md), with testing conventions and helper-gated test commands
- [Rust best practices](docs/tutorials/rust-best-practices.md), with examples from FFM code
- Performance baselines: [autocomplete](docs/autocomplete-benchmarks.md), [editor redraw](docs/editor-performance.md); [mutation report](docs/mutation-results.md)
- [Terminal interface quality](docs/ui-quality.md)
