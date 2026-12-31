"""Test scripts/lint.py `config` and `python` modes and missing-tool handling."""

import io
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import lint  # noqa: E402
import lint_checks  # noqa: E402


class PythonAndConfigModeTests(unittest.TestCase):
    def test_lint_config_invokes_config_checker_with_selected_python(self):
        calls = []
        with (
            patch.object(lint, "python", return_value="/custom/python"),
            patch.object(lint, "run", side_effect=calls.append),
        ):
            lint.lint_config()
        self.assertEqual(calls, [["/custom/python", "scripts/lint_config.py"]])

    def test_run_python_executes_ruff_and_mypy_when_both_tools_exist(self):
        calls = []
        output = io.StringIO()
        with (
            patch.object(lint_checks.shell_path, "find", return_value="/usr/bin/tool"),
            patch.object(lint_checks, "run", side_effect=calls.append),
            redirect_stdout(output),
        ):
            lint_checks.run_python()
        self.assertEqual(calls, [["ruff", "check", "."], ["mypy", *lint_checks.MYPY_TARGETS]])
        self.assertEqual(
            output.getvalue().splitlines(),
            ["→ ruff check .", f"→ mypy {' '.join(lint_checks.MYPY_TARGETS)}"],
        )

    def test_lint_python_prints_ok_after_checks(self):
        output = io.StringIO()
        with patch.object(lint, "run_python") as check_python, redirect_stdout(output):
            lint.lint_python()
        check_python.assert_called_once_with()
        self.assertEqual(output.getvalue().splitlines(), ["✓ python OK"])

    def test_run_python_exits_127_naming_missing_ruff_or_mypy(self):
        for missing, message in (
            ("ruff", lint_checks.RUFF_MISSING),
            ("mypy", lint_checks.MYPY_MISSING),
        ):
            with self.subTest(missing=missing):
                err = io.StringIO()

                def locate(name, cwd=None, absent=missing):
                    return None if name == absent else f"/usr/bin/{name}"

                with (
                    patch.object(lint_checks.shell_path, "find", side_effect=locate),
                    redirect_stderr(err),
                    self.assertRaises(SystemExit) as stopped,
                ):
                    lint_checks.run_python()
                self.assertEqual(stopped.exception.code, 127)
                self.assertEqual(err.getvalue(), f"{message}\n")


if __name__ == "__main__":
    unittest.main()
