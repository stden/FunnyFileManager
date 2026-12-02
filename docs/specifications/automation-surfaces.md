<!-- Purpose: Specifies automation entrypoints and their expected responsibilities. -->

# 📐 Automation Surfaces Specification

## 📖 Purpose

Define the repository-facing automation entry points that developers and AI agents can rely on consistently across local development and CI.

## 🎯 Scope

- GitHub Actions workflow under [tests.yml](../../.github/workflows/tests.yml) and toolchain pin in [rust-toolchain.toml](../../rust-toolchain.toml)
- Unix/Linux/macOS CLI launcher [ffm.py](../../ffm.py) and gate modules under [scripts/](../../scripts)
- Windows helper commands [ffm.cmd](../../ffm.cmd) and [x.cmd](../../x.cmd)
- Prompt-command documents under [.claude/commands/](../../.claude/commands)
- Repo-local skills under [.claude/skills/](../../.claude/skills) and agent guides ([AGENTS.md](../../AGENTS.md), [GEMINI.md](../../GEMINI.md), [CLAUDE.md](../../.claude/CLAUDE.md))

## 📐 Requirements

### 🚦 CI

- The default CI workflow ([tests.yml](../../.github/workflows/tests.yml)) must run on pushes to `main` and `master`, on pull requests, and on `schedule` / `workflow_dispatch` triggers.
- CI must use the exact Rust release pinned in [rust-toolchain.toml](../../rust-toolchain.toml) (`1.100.0`) rather than a floating toolchain.
- CI must run the test and coverage suites across `--features test-helpers`, `--all-features`, `--features test-helpers,s3`, and the separate `mcp/` and `colorer-sys/` crates (`--features test-helpers` unlocks helper-gated integration and BDD tests).
- CI configuration files must not contain unresolved merge markers.

### 💬 Local Commands

- Each Windows helper command ([ffm.cmd](../../ffm.cmd), [x.cmd](../../x.cmd)) must `cd /d "%~dp0"` to the repository root before invoking tools.
- Each helper must fail fast with a readable error if a required target CLI (such as `cargo`, `python`, `env.exe`, `cmake`, or `git`) is not installed.
- [ffm.cmd](../../ffm.cmd) and [ffm.py](../../ffm.py) must route explicit subcommands (`build`, `dev`, `run`, `test`, `coverage`, `release`, `profile`, `colorer`, `help`) cleanly and provide usage help by `help` or unknown arguments.

### 💬 Prompt Commands

- Prompt-command files in [.claude/commands/](../../.claude/commands) must describe reproducible steps, not vague goals.
- Commands that mention coverage or tests (such as [test.md](../../.claude/commands/test.md) and [mutate.md](../../.claude/commands/mutate.md)) must use the repository's feature flags and test targets accurately (`cargo test --features test-helpers`, `integration_suite` / `helpers_suite`, and `./ffm.py coverage` with its 100% floor in [coverage.py](../../scripts/coverage.py)).
- Commands must prefer `cargo test --features test-helpers` over bare `cargo test` when full behavior coverage is expected.

### 🎓 Skills

- Repo-local skills should live in a dedicated folder and be task-specific rather than tool-agnostic.
- Each skill must contain a `SKILL.md` with explicit triggers and a short workflow.
- Skills should point to bundled references only when the repo has non-obvious procedures or constraints worth reusing.

## 🚫 Non-Goals

- Defining hosted deployment or release automation
- Defining external cloud secrets management
- Mandating a specific AI vendor for repository automation
