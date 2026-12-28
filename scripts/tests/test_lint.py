"""Check every lint.py mode's steps, order, messages and exit status against fakes.

Spelling, failures and signals have test_lint_*.py files of their own, and
lint_case.py holds the checkout and the expected steps that they share.
"""

import os
import sys
import unittest
from typing import ClassVar

import lint_case
from sandbox import Sandbox


class ModeTests(unittest.TestCase):
    MODES: ClassVar[dict[tuple[str, ...], tuple[list[tuple[str, list[str], str]], list[str]]]] = {
        (): (lint_case.ALL, lint_case.ALL_LINES),
        ("all",): (lint_case.ALL, lint_case.ALL_LINES),
        ("",): (lint_case.ALL, lint_case.ALL_LINES),
        ("fmt",): (lint_case.FMT_CHECK, [*lint_case.FMT_CHECK_LINES, "✓ fmt OK"]),
        ("spelling",): ([lint_case.SPELLING], [lint_case.SPELLING_LINE, "✓ spelling OK"]),
        ("markdown",): ([lint_case.MARKDOWN], ["✓ markdown OK"]),
        ("complexity",): ([lint_case.COMPLEXITY], []),
        ("duplication",): ([lint_case.DUPLICATION], []),
        ("config",): ([lint_case.CONFIG], []),
        ("python",): (lint_case.PYTHON_CHECKS, [*lint_case.PYTHON_LINES, "✓ python OK"]),
        ("clippy",): (lint_case.PREFLIGHT + lint_case.CLIPPY_MATRIX, [*lint_case.CLIPPY_LINES, "✓ clippy OK"]),
        ("clippy-fast",): ([*lint_case.PREFLIGHT, lint_case.CLIPPY_DEFAULT],
                           [lint_case.CLIPPY_DEFAULT_LINE, "✓ clippy OK (default features)"]),
        ("doc",): (lint_case.PREFLIGHT + lint_case.DOC_MATRIX, [*lint_case.DOC_LINES, "✓ doc OK"]),
        ("fix",): (
            lint_case.PREFLIGHT + lint_case.FMT_FIX + [lint_case.MARKDOWN_FIX]
            + lint_case.CLIPPY_MATRIX + lint_case.DOC_MATRIX + [lint_case.COVERAGE],
            lint_case.FMT_FIX_LINES + lint_case.CLIPPY_LINES + lint_case.DOC_LINES
            + ["✓ lint OK after format (fmt + markdown + clippy + doc + coverage)"],
        ),
        ("self-test",): (lint_case.PREFLIGHT + lint_case.SELF_TEST, ["✓ spelling self-test OK"]),
        ("architecture",): (lint_case.PREFLIGHT + lint_case.ARCHITECTURE, [lint_case.ARCHITECTURE_LINE]),
        ("coverage",): ([*lint_case.PREFLIGHT, lint_case.COVERAGE], []),
    }

    def test_each_mode_runs_its_steps_in_order_and_reports_success(self):
        for args, (expected_steps, expected_lines) in self.MODES.items():
            with self.subTest(mode=args):
                sandbox = lint_case.gate_sandbox(self)
                result = sandbox.run("scripts/lint.py", *args, env=lint_case.checks_env(sandbox))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.splitlines(), expected_lines)
                self.assertEqual(result.stderr, "")
                self.assertEqual(lint_case.steps(sandbox), expected_steps)

    def test_crates_without_a_manifest_are_skipped(self):
        root_only = [step for step in lint_case.ALL if step[2] == lint_case.ROOT]
        sandbox = lint_case.gate_sandbox(self, crates=())
        result = sandbox.run("scripts/lint.py", env=lint_case.checks_env(sandbox))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(lint_case.steps(sandbox), root_only)
        self.assertNotIn("mcp/", result.stdout)
        self.assertNotIn("colorer-sys/", result.stdout)

    def test_it_works_from_the_checkout_root_whatever_the_callers_directory(self):
        sandbox = lint_case.gate_sandbox(self)
        result = sandbox.run("scripts/lint.py", "architecture", cwd=sandbox.home, env=lint_case.checks_env(sandbox))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(lint_case.steps(sandbox), lint_case.PREFLIGHT + lint_case.ARCHITECTURE)

    def test_announcements_stay_in_order_with_the_commands_output(self):
        sandbox = lint_case.gate_sandbox(self)
        sandbox.fake("cargo", stdout="cargo output\n")
        result = sandbox.run("scripts/lint.py", "fmt", env=lint_case.checks_env(sandbox))
        self.assertEqual(result.stdout.splitlines(), [
            lint_case.FMT_CHECK_LINES[0], "cargo output",
            lint_case.FMT_CHECK_LINES[1], "cargo output",
            "cargo output",
            "✓ fmt OK",
        ])


class PythonTests(unittest.TestCase):
    def test_python_checks_default_to_the_interpreter_running_lint(self):
        record = "import os, sys\nwith open('interpreters', 'a') as log:\n    log.write(sys.executable + '\\n')\n"
        for extra in ({}, {"PYTHON": ""}):
            with self.subTest(env=extra):
                sandbox = lint_case.gate_sandbox(self)
                sandbox.write("scripts/test_readability.py", record)
                sandbox.write("scripts/test_recording.py", record)
                result = sandbox.run("scripts/lint.py", "architecture", env=extra)
                self.assertEqual(result.returncode, 0, result.stderr)
                used = (sandbox.repo / "interpreters").read_text(encoding="utf-8").splitlines()
                self.assertEqual(used, [sys.executable, sys.executable])

    def test_the_preflight_runs_with_lints_own_interpreter_not_python(self):
        sandbox = lint_case.gate_sandbox(self)
        result = sandbox.run("scripts/lint.py", "clippy-fast", env=lint_case.checks_env(sandbox))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(sandbox.calls(lint_case.CHECKS), [])
        self.assertEqual(lint_case.steps(sandbox)[:1], lint_case.PREFLIGHT)

    def test_a_python_set_by_the_caller_reaches_every_step_resolved(self):
        # A PYTHON the caller set reaches every step resolved; an unset one stays unset.
        cases = [({}, None), ({"PYTHON": ""}, sys.executable), ({"PYTHON": "/opt/python"}, "/opt/python")]
        for extra, seen in cases:
            with self.subTest(env=extra):
                sandbox = lint_case.gate_sandbox(self)
                result = sandbox.run("scripts/lint.py", "clippy-fast", env=extra)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual({call.env.get("PYTHON") for call in sandbox.calls()}, {seen})


class EnvironmentTests(unittest.TestCase):
    def test_every_step_sees_its_own_directory_as_pwd(self):
        sandbox = lint_case.gate_sandbox(self)
        result = sandbox.run("scripts/lint.py", env=lint_case.checks_env(sandbox, PWD=str(sandbox.home)))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(sandbox.calls()), len(lint_case.ALL))
        for call in sandbox.calls():
            self.assertEqual(call.env["PWD"], call.cwd, call.args)

    def test_the_marks_are_utf8_whatever_the_output_encoding(self):
        # A Windows pipe (cp1252, cp866) or a Latin-1 locale cannot encode → or ✓.
        for encoding in ("cp1252", "cp866", "latin-1", "ascii"):
            with self.subTest(encoding=encoding):
                sandbox = lint_case.gate_sandbox(self)
                result = sandbox.run(
                    "scripts/lint.py", "fmt",
                    env=lint_case.checks_env(sandbox, PYTHONUTF8="0", PYTHONIOENCODING=encoding),
                )
                self.assertEqual((result.returncode, result.stderr), (0, ""))
                self.assertEqual(result.stdout.splitlines(), [*lint_case.FMT_CHECK_LINES, "✓ fmt OK"])


class PathTests(unittest.TestCase):
    def test_cargo_and_typos_behind_a_tilde_path_entry_are_found_as_bash_finds_them(self):
        sandbox = lint_case.gate_sandbox(self)
        path = sandbox.tilde_path("cargo", "typos")
        result = sandbox.run("scripts/lint.py", env=lint_case.checks_env(sandbox, PATH=path))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(lint_case.steps(sandbox), lint_case.ALL)

    def test_a_relative_path_entry_is_taken_from_each_steps_own_directory(self):
        # As after bash's `cd "$ROOT"` and `(cd mcp && cargo ...)`, whatever the caller's directory.
        sandbox = lint_case.gate_sandbox(self)
        for crate, name in ((sandbox.home, "caller"), (sandbox.repo, "root"),
                            (sandbox.repo / "mcp", "mcp"), (sandbox.repo / "colorer-sys", "colorer")):
            sandbox.fake(f"cargo in {name}", path=crate / "tools/cargo")
        env = {"PATH": os.pathsep.join(["tools", str(sandbox.bin)])}
        result = sandbox.run("scripts/lint.py", "fmt", cwd=sandbox.home, env=env)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual([call.name for call in sandbox.calls()],
                         ["cargo in root", "cargo in mcp", "cargo in colorer"])


class ArgumentTests(unittest.TestCase):
    def test_help_prints_every_mode_without_running_anything(self):
        for args in (("help",), ("-h",), ("--help",), ("-h", "fmt")):
            with self.subTest(args=args):
                sandbox = lint_case.gate_sandbox(self)
                result = sandbox.run("scripts/lint.py", *args, env=lint_case.checks_env(sandbox))
                self.assertEqual((result.returncode, result.stderr), (0, ""))
                lines = result.stdout.splitlines()
                self.assertEqual(lines[0], "Run the Rust linter gate used by CI, pre-commit, and `./ffm.py lint`.")
                self.assertEqual(lines[-1], "Exit non-zero on the first failure. Matches `.github/workflows/tests.yml` lint job.")
                for mode in lint_case.MODE_NAMES[1:]:
                    self.assertTrue(any(line.startswith(f"  scripts/lint.py {mode} ") for line in lines), mode)
                self.assertEqual(sandbox.calls(), [])

    def test_an_unknown_mode_exits_2_naming_the_valid_ones_before_the_preflight(self):
        # "--" and "-x" are modes too; neither is a valid one.
        for args in (("bogus",), ("--",), ("--", "fmt"), ("-x",)):
            with self.subTest(args=args):
                sandbox = lint_case.gate_sandbox(self)
                result = sandbox.run("scripts/lint.py", *args, env=lint_case.checks_env(sandbox))
                expected = f"unknown mode: {args[0]} (try: {'|'.join(lint_case.MODE_NAMES)}|help)\n"
                self.assertEqual((result.returncode, result.stdout, result.stderr), (2, "", expected))
                self.assertEqual(sandbox.calls(), [])

    def test_words_after_the_mode_are_ignored(self):
        for args in (("fmt", "extra"), ("fmt", "-h"), ("fmt", "--", "bogus")):
            with self.subTest(args=args):
                sandbox = lint_case.gate_sandbox(self)
                result = sandbox.run("scripts/lint.py", *args, env=lint_case.checks_env(sandbox))
                self.assertEqual((result.returncode, result.stderr), (0, ""))
                self.assertEqual(result.stdout.splitlines(), [*lint_case.FMT_CHECK_LINES, "✓ fmt OK"])
                self.assertEqual(lint_case.steps(sandbox), lint_case.FMT_CHECK)


class ScriptFileTests(unittest.TestCase):
    def test_lint_is_an_executable_python3_script(self):
        path = Sandbox(self).copy("scripts/lint.py")
        self.assertTrue(path.read_text(encoding="utf-8").startswith("#!/usr/bin/env python3\n"))
        self.assertTrue(os.access(path, os.X_OK))


if __name__ == "__main__":
    unittest.main()
