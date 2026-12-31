#!/usr/bin/env python3
"""Measure line coverage contributed strictly by the BDD test suites."""

import argparse
import errno
import os
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coverage_lcov
import coverage_rust
import lint_steps

SUITES: dict[str, tuple[str, str, tuple[str, ...], tuple[str, ...], str]] = {
    "mcp": (
        "mcp/Cargo.toml",
        "mcp-all",
        ("--test", "bdd"),
        ("--test", "application_sessions", "--", "--ignored", "bdd::"),
        "/mcp/src/",
    ),
    "root": (
        "Cargo.toml",
        "root-all",
        ("--test", "bdd", "--test", "bdd_ru", "--test", "tui_bdd"),
        ("--lib", "recent_features_bdd"),
        "/src/",
    ),
}


def arguments(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", choices=("all", "root", "mcp"), default="all")
    parser.add_argument("--min-percent", type=float, default=None)
    parser.add_argument("--top", type=int, default=15)
    parser.add_argument("--output-dir", default=None)
    return parser.parse_args(argv)


def clear_profraw(target_root: Path) -> None:
    if not target_root.exists():
        return
    for stale in target_root.rglob("*.profraw"):
        stale.unlink()


def base_command(manifest: str) -> list[str]:
    command = [
        "cargo", "llvm-cov", "test",
        "--manifest-path", str(lint_steps.ROOT / manifest),
        "--all-features", "--no-cfg-coverage", "--no-fail-fast", "--no-report",
    ]
    if os.name == "nt":
        command.append("--no-rustc-wrapper")
    return command


def collect_suite(name: str, out_dir: Path, environment: dict[str, str]) -> tuple[Path, str]:
    manifest, cfg_name, primary, extra, marker = SUITES[name]
    coverage_rust.prepare_target(environment)
    clear_profraw(lint_steps.ROOT / environment["CARGO_LLVM_COV_TARGET_DIR"])
    base = base_command(manifest)
    coverage_rust.execute([*base, *primary], environment)
    if name != "mcp" or Path(environment["FFM_APPLICATION_TEST_BINARY"]).is_file():
        coverage_rust.execute([*base, *extra], environment)
    lcov_path = out_dir / f"bdd-{name}.lcov"
    coverage_rust.execute([
        "cargo", "llvm-cov", "report",
        "--manifest-path", str(lint_steps.ROOT / manifest),
        "--lcov", "--skip-functions",
        "--ignore-filename-regex", coverage_rust.ignore_regex(cfg_name),
        "--output-path", str(lcov_path),
    ], environment)
    return lcov_path, marker


def module_bucket(source: str, marker: str) -> str:
    normalized = source.replace("\\", "/")
    idx = normalized.lower().find(marker.lower())
    rel = normalized[idx + len(marker):] if idx >= 0 else normalized
    return rel.split("/", 1)[0]


def summarize(name: str, marker: str, lcov_path: Path, top_n: int) -> tuple[int, int, float]:
    records = coverage_lcov.rows(lcov_path)
    covered = sum(row[1] for row in records)
    total = sum(row[2] for row in records)
    percent = 100.0 * covered / total
    print(f"BDD coverage ({name}): {covered}/{total} lines ({percent:.2f}%) across {len(records)} files")
    buckets: dict[str, list[int]] = defaultdict(lambda: [0, 0])
    for source, file_cov, file_tot, _ in records:
        pair = buckets[module_bucket(source, marker)]
        pair[0] += file_cov
        pair[1] += file_tot
    ranked = sorted(buckets.items(), key=lambda kv: kv[1][1] - kv[1][0], reverse=True)
    for mod, (mod_cov, mod_tot) in ranked[: max(top_n, 0)]:
        uncov = mod_tot - mod_cov
        if uncov:
            print(f"  {mod:24s} {mod_cov:6d}/{mod_tot:6d} ({100.0 * mod_cov / mod_tot:5.1f}%) uncov={uncov}")
    return covered, total, percent


def run_suites(options: argparse.Namespace, out_dir: Path) -> int:
    environment = coverage_rust.compiler_environment(out_dir)
    selected = ("mcp", "root") if options.suite == "all" else (options.suite,)
    passed = True
    for name in selected:
        lcov_path, marker = collect_suite(name, out_dir, environment)
        _, _, percent = summarize(name, marker, lcov_path, options.top)
        if options.min_percent is not None and percent < options.min_percent:
            print(
                f"bdd_coverage: {name} {percent:.2f}% is below required {options.min_percent:.2f}%",
                file=sys.stderr,
            )
            passed = False
    return 0 if passed else 1


def main(argv: list[str] | None = None) -> int:
    lint_steps.use_utf8_output()
    options = arguments(sys.argv[1:] if argv is None else argv)
    default_dir = lint_steps.ROOT / "target/coverage-bdd"
    out_dir = Path(options.output_dir).resolve() if options.output_dir else default_dir.resolve()
    try:
        out_dir.mkdir(parents=True, exist_ok=True)
        return run_suites(options, out_dir)
    except subprocess.CalledProcessError as problem:
        print(f"bdd_coverage: command failed: {problem.cmd}", file=sys.stderr)
        return lint_steps.exit_status(problem.returncode, problem.cmd)
    except (OSError, ValueError) as problem:
        print(f"bdd_coverage: {problem}", file=sys.stderr)
        return 127 if isinstance(problem, OSError) and problem.errno == errno.ENOENT else 1


if __name__ == "__main__":
    lint_steps.exit_with(main)
