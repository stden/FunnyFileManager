<!-- Purpose: Lean agent entry point — rules, commands, and pointers. Full reference: AGENTS_FULL.md -->

# FunnyFileManager — Agent Entry Point

Stack: Rust 1.100.1 · ratatui · crossterm. `mcp/` ships the `ffm-mcp` server (63 tools) as a separate process.

**Full reference (architecture, module map, Rust rules, testing, commit guide):** → [`AGENTS_FULL.md`](AGENTS_FULL.md)

## Start Here

1. Read `docs/knowledge-base/00-index.md` for topic navigation.
2. Key modules on demand: `02-architecture/`, `03-rust-best-practices/`, `05-testing/`, `09-far-manager-compatibility/`.

## Build & Test

```bash
cargo build --release               # optimized binary → target/release/
cargo run                           # dev run
cargo test                          # unit + integration tests
cargo test --features test-helpers  # include helper-gated tests
cargo clippy -- -D warnings         # lint (fail on warnings)
cargo fmt                           # format
./ffm.py lint                       # full gate, including strict 100% coverage
./ffm.py coverage                   # all production Rust + Python line coverage
```

Coverage requires `cargo-llvm-cov`, `llvm-tools`, and the Python dependency in
`requirements-coverage.txt`. Use that Python interpreter to run `ffm.py`.
The gate includes all Rust features, build scripts and Python subprocesses;
Windows and native Colorer CI jobs measure code compiled only in those environments.

## Core Rules (non-negotiable)

- No `unwrap()`/`expect()` outside tests — use `?` for error propagation.
- No `mod.rs` files — use `foo.rs` + `foo/` (Rust 2018 layout; `mod_module_files` enforces it).
- No file over 200 lines — `tests/file_line_limit_test.rs` enforces it.
- `pub(crate)` by default; `pub` only for what `lib.rs` re-exports or `tests/` exercises.
- Enums for state, newtypes for domain values — make illegal states unrepresentable.
- TDD: write the failing test first, then implement the smallest complete change.
- Run `./ffm.py lint` + `cargo test` before every commit.
- Commit with Conventional Commits (`feat:`, `fix:`, `chore:`, etc.).
- When a task is done, `git add`, commit and push to `main`: pull first (`git pull --rebase`) and pass the quality gate.
- Keep history linear: no merge commits. Bring branches in with `git rebase` or `git cherry-pick`, and never force-push `main` unless asked.

## Do NOT Touch

- `coverage/` — stored artifacts; update only when refreshing coverage intentionally.
- `target/` — Cargo build output (git-ignored).
- `rust-toolchain.toml` — bump in its own commit only.
- Complexity thresholds in `clippy.toml` — do not raise them.
- `tests/module_boundaries_test.rs` — any file it names is a two-file change (file + test).

## Rust Best Practices

- **Errors & panics**: Propagate with `?` and typed `thiserror` enums; never `unwrap()`, `expect()`, `panic!()`, `as` casts (`cast_possible_truncation` / `as_conversions` — use `TryFrom`/`from`), direct slice indexing (`slice.get(...)` instead), or swallowed `Result`s (`unused_result_ok` / `let_underscore_must_use`).
- **Types, scope & allocations**: Model mutually exclusive states with enums and validated domain values with newtypes; default visibility to `pub(crate)` (keep helpers private/`pub(super)`); keep functions `<= 30` lines and shallow; borrow (`&str`, `&[T]`) instead of cloning; avoid `to_string()` on literals, `format_push_string`, `PathBuf::new()` + `.push()`, and `clone_on_ref_ptr`.
- **Security & bounded I/O**: Cap config/network reads, retries, and pagination (`take` / `collect_bounded_body`); traverse directories with `symlink_metadata` without following symlinks; on Windows resolve tools via `platform::system_directory()` and decode console output via `platform::decode_oem`. Never print raw `stdout`/`stderr` or `{:?}` in production (`print_stdout`/`use_debug`).
- **`unsafe` discipline**: `mcp/` uses `unsafe_code = "forbid"`. Root allowlists FFI files via `tests/unsafe_boundary_test.rs`; keep every `unsafe` fn body guarded by `unsafe_op_in_unsafe_fn`, one operation per `unsafe {}` block, and an accurate `// SAFETY:` comment above each block.
- **Linter enforcement**: Keep `[lints.rust]`, `[lints.clippy]`, and `[lints.rustdoc]` in `Cargo.toml`, `mcp/Cargo.toml`, and `colorer-sys/Cargo.toml` synchronized with `scripts/lint_policy.py` and run `python scripts/lint.py clippy`, `python scripts/lint.py doc`, and `python scripts/test_lint_policy.py` after lint or manifest changes. Also run `python scripts/lint.py config` (TOML/JSON syntax, duplicate keys, trailing spaces, and MSRV) and `python scripts/lint.py python` (`ruff` with security `S` rules + `mypy`) after Python or config edits.

## Where Changes Belong (quick map)

| Change                       | Owner                                           |
| ---------------------------- | ----------------------------------------------- |
| Main-view hotkey             | `src/action.rs` → `src/application/dispatch.rs` |
| Editor key / command         | `src/action/editor.rs` → `src/popup/editor.rs`  |
| File / shell / viewer effect | `src/ops/<module>`                              |
| Application state            | `src/models.rs`                                 |
| Shared plain data / intent   | `src/values/` / `src/command/language/`         |
| Rendering / layout           | `src/ui.rs`                                     |
| MCP tool                     | `mcp/src/`                                      |

Full detail → [`AGENTS_FULL.md`](AGENTS_FULL.md)
