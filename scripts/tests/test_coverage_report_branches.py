"""Pin Python branch coverage validation to exact native JSON counts."""

import importlib
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path


def python_branch_report(covered=2, count=2, missing=None, total_covered=None):
    lines = {"covered_lines": 2, "num_statements": 2, "percent_covered": 100}
    file_branches = {"covered_branches": covered, "num_branches": count}
    total_branches = {
        "covered_branches": covered if total_covered is None else total_covered,
        "num_branches": count,
    }
    return {
        "totals": {**lines, **total_branches},
        "files": {
            "ffm.py": {
                "summary": {**lines, **file_branches},
                "missing_lines": [],
                "missing_branches": [] if missing is None else missing,
            }
        },
    }


class PythonBranchReportTests(unittest.TestCase):
    def setUp(self):
        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
        self.addCleanup(sys.path.pop, 0)
        self.checker = importlib.import_module("coverage_report")
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.path = Path(temporary.name) / "report.json"

    def check(self, report):
        self.path.write_text(json.dumps(report), encoding="utf-8")
        with redirect_stdout(StringIO()), redirect_stderr(StringIO()):
            return self.checker.check_python(self.path)

    def test_complete_branch_report_passes(self):
        self.assertTrue(self.check(python_branch_report()))

    def test_a_single_uncovered_branch_never_rounds_up_to_passing(self):
        self.assertFalse(self.check(python_branch_report(99999, 100000, missing=[[10, 12]])))

    def test_zero_branches_report_passes(self):
        self.assertTrue(self.check(python_branch_report(0, 0, missing=[])))

    def test_per_file_branch_mismatch_fails(self):
        with self.assertRaises(ValueError):
            self.check(python_branch_report(1, 2, missing=[[3, 4]], total_covered=2))

    def test_invalid_branch_counts_and_lists_fail(self):
        for bad in (
            python_branch_report(-1, 2, missing=[]),
            python_branch_report(3, 2, missing=[]),
            python_branch_report(1, 2, missing=[[3, 4], [5, 6]]),
            python_branch_report(1, 2, missing=[[0, 4]]),
            python_branch_report(1, 2, missing=[[3]]),
            python_branch_report(1, 2, missing="3->4"),
            python_branch_report(1, 2, missing=[[3, -1], [3, -1]]),
        ):
            with self.subTest(report=bad), self.assertRaises(ValueError):
                self.check(bad)

    def test_an_uncovered_function_exit_is_reported_not_rejected(self):
        # coverage.py writes a function's exit as minus the line of its `def`.
        report = python_branch_report(1, 2, missing=[[4, -3]])
        self.path.write_text(json.dumps(report), encoding="utf-8")
        output = StringIO()
        with redirect_stdout(output), redirect_stderr(output):
            self.assertFalse(self.checker.check_python(self.path))
        self.assertIn("4->exit", output.getvalue())

    def test_missing_branches_null_or_omitted(self):
        report = python_branch_report(2, 2)
        del report["files"]["ffm.py"]["missing_branches"]
        self.assertTrue(self.check(report))
        report["files"]["ffm.py"]["missing_branches"] = None
        with self.assertRaises(ValueError):
            self.check(report)


if __name__ == "__main__":
    unittest.main()
