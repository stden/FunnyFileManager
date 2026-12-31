"""Check the `doc` lint mode across all crates, `RUSTDOCFLAGS`, and gate sync."""

import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

TESTS = Path(__file__).resolve().parent
REPO = TESTS.parent.parent
sys.path.insert(0, str(TESTS))
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "scripts"))
import ffm_case  # noqa: E402
import lint  # noqa: E402
import lint_case  # noqa: E402
import lint_checks  # noqa: E402
import lint_steps  # noqa: E402
import test_ffm_gates  # noqa: E402

import ffm  # noqa: E402


class DocGateTests(unittest.TestCase):
    def test_run_doc_checks_root_all_features_and_every_extra_crate(self):
        calls = []
        output = io.StringIO()

        def record(command, cwd=lint_checks.ROOT, env=None):
            calls.append((command, cwd, env))

        with patch.object(lint_checks, "run", side_effect=record), patch.object(
            lint_checks, "has_crate", return_value=True
        ), redirect_stdout(output):
            lint_checks.run_doc()

        self.assertEqual(output.getvalue().splitlines(), lint_case.DOC_LINES)
        expected = [
            (["cargo", "doc", "--no-deps", "--all-features"], lint_checks.ROOT, lint_checks.RUSTDOC_ENV),
            (["cargo", "doc", "--no-deps"], lint_checks.ROOT / "mcp", lint_checks.RUSTDOC_ENV),
            (["cargo", "doc", "--no-deps"], lint_checks.ROOT / "colorer-sys", lint_checks.RUSTDOC_ENV),
        ]
        self.assertEqual(calls, expected)

    def test_run_doc_skips_missing_extra_crates(self):
        calls = []
        with patch.object(lint_checks, "run", side_effect=lambda *a, **kw: calls.append((a, kw))), patch.object(
            lint_checks, "has_crate", return_value=False
        ), redirect_stdout(io.StringIO()):
            lint_checks.run_doc()

        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][0][0], ["cargo", "doc", "--no-deps", "--all-features"])

    def test_lint_doc_reports_ok_after_run_doc(self):
        output = io.StringIO()
        with patch.object(lint, "run_doc") as check_docs, redirect_stdout(output):
            lint.lint_doc()
        check_docs.assert_called_once_with()
        self.assertEqual(output.getvalue().splitlines(), ["✓ doc OK"])

    def test_run_step_merges_env_overrides_and_sets_pwd(self):
        with tempfile.TemporaryDirectory() as directory, tempfile.TemporaryDirectory() as home_dir:
            cwd = Path(directory).resolve()
            out_file = Path(home_dir) / "env.txt"
            code = (
                "import os, pathlib; "
                f"pathlib.Path({str(out_file)!r}).write_text("
                "f\"{os.environ['RUSTDOCFLAGS']}\\n{os.environ['PWD']}\", encoding='utf-8')"
            )
            with patch.dict(os.environ, {"RUSTDOCFLAGS": "-A warnings"}):
                status = lint_steps.run_step([sys.executable, "-c", code], cwd=cwd, env=lint_checks.RUSTDOC_ENV)
            self.assertEqual(status, 0)
            self.assertEqual(out_file.read_text(encoding="utf-8").splitlines(), ["-D warnings", str(cwd)])

    def test_doc_mode_and_labels_stay_synchronized_across_gates_and_tests(self):
        self.assertEqual(tuple(lint.MODES), lint_case.MODE_NAMES)
        self.assertEqual(lint_case.ALL_LINES[-1], f"✓ lint OK ({test_ffm_gates.LINT_CHECKS})")
        self.assertEqual(ffm.__doc__.strip(), ffm_case.HELP.strip())
        self.assertIn(f"({test_ffm_gates.LINT_CHECKS}; see scripts/lint.py)", " ".join(ffm.__doc__.split()))


if __name__ == "__main__":
    unittest.main()
