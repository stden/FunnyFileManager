"""Unit tests for scripts/bdd_coverage.py covering CLI, execution, LCOV parsing, and thresholds."""

import contextlib
import errno
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
import bdd_coverage  # noqa: E402


def write_lcov(path: Path, body: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8")


SAMPLE_LCOV = (
    "SF:/repo/src/ops/win_opt.rs\nDA:1,1\nDA:2,0\nend_of_record\n"
    "SF:/repo/src/ui/holiday.rs\nDA:1,1\nDA:2,1\nend_of_record\n"
)


class BddCoverageTests(unittest.TestCase):
    def fake_env(self, root: Path, has_app_bin: bool) -> dict[str, str]:
        target_dir = root / "cov-target"
        target_dir.mkdir(parents=True, exist_ok=True)
        (target_dir / "stale.profraw").write_text("stale", encoding="utf-8")
        app_bin = root / ("ffm.exe" if has_app_bin else "missing.exe")
        if has_app_bin:
            app_bin.write_text("bin", encoding="utf-8")
        return {
            "CARGO_LLVM_COV_TARGET_DIR": str(target_dir),
            "FFM_APPLICATION_TEST_BINARY": str(app_bin),
        }

    def test_root_suite_runs_expected_commands_and_enforces_threshold(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            env = self.fake_env(tmp_path, has_app_bin=False)
            seen: list[list[str]] = []

            def fake_execute(cmd: list[str], _env: dict[str, str]) -> None:
                seen.append(cmd)
                if "report" in cmd:
                    write_lcov(Path(cmd[cmd.index("--output-path") + 1]), SAMPLE_LCOV)

            stdout = io.StringIO()
            stderr = io.StringIO()
            with (
                patch.object(bdd_coverage.lint_steps, "ROOT", tmp_path),
                patch.object(bdd_coverage.lint_steps, "use_utf8_output"),
                patch.object(bdd_coverage.coverage_rust, "compiler_environment", return_value=env),
                patch.object(bdd_coverage.coverage_rust, "prepare_target"),
                patch.object(bdd_coverage.coverage_rust, "execute", side_effect=fake_execute),
                contextlib.redirect_stdout(stdout),
                contextlib.redirect_stderr(stderr),
            ):
                rc_ok = bdd_coverage.main(["--suite", "root", "--min-percent", "70", "--top", "1"])
                rc_low = bdd_coverage.main([
                    "--suite", "root", "--min-percent", "80", "--output-dir", str(tmp_path / "out"),
                ])

            self.assertEqual((rc_ok, rc_low), (0, 1))
            self.assertIn("75.00%", stdout.getvalue())
            self.assertIn("below required 80.00%", stderr.getvalue())
            self.assertTrue(any("--lib" in c and "recent_features_bdd" in c for c in seen))
            self.assertFalse((Path(env["CARGO_LLVM_COV_TARGET_DIR"]) / "stale.profraw").exists())

    def test_all_suites_and_mcp_application_sessions_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            mcp_lcov = "SF:/repo/mcp/src/cli.rs\nDA:1,1\nend_of_record\n"
            for has_bin in (False, True):
                env = self.fake_env(tmp_path, has_app_bin=has_bin)
                calls: list[list[str]] = []

                def fake_exec(cmd: list[str], _env: dict[str, str], log: list[list[str]] = calls) -> None:
                    log.append(cmd)
                    if "report" in cmd:
                        out = Path(cmd[cmd.index("--output-path") + 1])
                        write_lcov(out, mcp_lcov if "mcp" in out.name else SAMPLE_LCOV)

                with (
                    patch.object(bdd_coverage.lint_steps, "ROOT", tmp_path),
                    patch.object(bdd_coverage.lint_steps, "use_utf8_output"),
                    patch.object(bdd_coverage.coverage_rust, "compiler_environment", return_value=env),
                    patch.object(bdd_coverage.coverage_rust, "prepare_target"),
                    patch.object(bdd_coverage.coverage_rust, "execute", side_effect=fake_exec),
                    contextlib.redirect_stdout(io.StringIO()),
                ):
                    rc = bdd_coverage.main(["--suite", "all", "--top", "0", "--output-dir", str(tmp_path / "r")])
                self.assertEqual(rc, 0)
                ran_app = any("application_sessions" in c for c in calls)
                self.assertEqual(ran_app, has_bin)

    def test_windows_wrapper_flag_and_missing_target_dir(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            bdd_coverage.clear_profraw(tmp_path / "does-not-exist")
            with patch.object(os, "name", "posix"):
                self.assertNotIn("--no-rustc-wrapper", bdd_coverage.base_command("Cargo.toml"))
            with patch.object(os, "name", "nt"):
                self.assertIn("--no-rustc-wrapper", bdd_coverage.base_command("Cargo.toml"))

    def test_error_handlers_and_cli_help_entrypoint(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            with (
                patch.object(bdd_coverage.lint_steps, "use_utf8_output"),
                patch.object(bdd_coverage.coverage_rust, "compiler_environment", side_effect=OSError(errno.ENOENT, "missing")),
                contextlib.redirect_stderr(io.StringIO()),
            ):
                self.assertEqual(bdd_coverage.main(["--output-dir", str(tmp_path)]), 127)
            with (
                patch.object(bdd_coverage.lint_steps, "use_utf8_output"),
                patch.object(bdd_coverage.coverage_rust, "compiler_environment", side_effect=subprocess.CalledProcessError(2, ["cargo"])),
                contextlib.redirect_stderr(io.StringIO()),
            ):
                self.assertEqual(bdd_coverage.main(["--output-dir", str(tmp_path)]), 2)

        help_run = subprocess.run(
            [sys.executable, str(SCRIPTS / "bdd_coverage.py"), "--help"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(help_run.returncode, 0, help_run.stderr)
        self.assertIn("--suite", help_run.stdout)


if __name__ == "__main__":
    unittest.main()
