"""Cover remaining Python control-flow, signal, and entrypoint branches."""

import importlib
import importlib.util
import os
import signal
import subprocess
import sys
import tempfile
import types
import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from unittest.mock import MagicMock, patch

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS = ROOT / "scripts"


def import_module_from(directory: Path, name: str):
    """Import `name` with `directory` temporarily first on `sys.path`."""
    saved = sys.path[:]
    try:
        sys.path.insert(0, str(directory))
        return importlib.import_module(name)
    finally:
        sys.path[:] = saved


class EntrypointImportTests(unittest.TestCase):
    def test_entrypoint_modules_are_importable_without_running_main(self):
        saved = sys.path[:]
        try:
            sys.path.insert(0, str(ROOT))
            sys.path.insert(0, str(SCRIPTS))
            for name in (
                "ffm",
                "k9s_eks",
                "mutants_verdict",
                "test_format_markdown",
                "test_recording",
            ):
                with self.subTest(module=name):
                    importlib.import_module(name)
            importlib.import_module("src.recording.replay")
            # Avoid the installed `coverage` package already cached in sys.modules.
            spec = importlib.util.spec_from_file_location("ffm_coverage_script", SCRIPTS / "coverage.py")
            if spec is None or spec.loader is None:
                self.fail("cannot load scripts/coverage.py")
            spec.loader.exec_module(importlib.util.module_from_spec(spec))
        finally:
            sys.path[:] = saved


class LauncherAndLintBranchTests(unittest.TestCase):
    def test_ffm_default_command_skips_build_when_binary_exists(self):
        ffm = import_module_from(ROOT, "ffm")
        with (
            patch.object(ffm, "check_rust"),
            patch.object(ffm.os.path, "isfile", return_value=True),
            patch.object(ffm, "build") as build_mock,
            patch.object(ffm, "launch") as launch_mock,
        ):
            ffm.default_command(["--version"])
        build_mock.assert_not_called()
        launch_mock.assert_called_once_with("debug", ["--version"])

    def test_ffm_main_tolerates_missing_unix_signals(self):
        ffm = import_module_from(ROOT, "ffm")
        no_unix_signals = types.SimpleNamespace(SIG_DFL=signal.SIG_DFL)
        with (
            patch.object(ffm, "signal", no_unix_signals),
            patch.object(ffm, "enter_root"),
            redirect_stdout(StringIO()),
        ):
            self.assertEqual(ffm.main(["help"]), 0)

    def test_launcher_and_lint_steps_keep_sigint_ignored(self):
        launcher = import_module_from(SCRIPTS, "launcher_process")
        lint_steps = import_module_from(SCRIPTS, "lint_steps")
        done = subprocess.CompletedProcess([], 0)
        with (
            patch.object(launcher.signal, "getsignal", return_value=signal.SIG_IGN),
            patch.object(launcher.signal, "signal") as sig_mock,
            patch.object(launcher.subprocess, "run", return_value=done),
        ):
            self.assertEqual(launcher.run(["true"]), 0)
        sig_mock.assert_called_once_with(signal.SIGINT, signal.SIG_IGN)
        with (
            patch.object(lint_steps.signal, "getsignal", return_value=signal.SIG_IGN),
            patch.object(lint_steps.signal, "signal") as sig_mock,
            patch.object(lint_steps.subprocess, "run", return_value=done),
        ):
            self.assertEqual(lint_steps.run_step(["true"]), 0)
        sig_mock.assert_called_once_with(signal.SIGINT, signal.SIG_IGN)

    def test_lint_steps_handles_missing_sigpipe_and_absent_streams(self):
        lint_steps = import_module_from(SCRIPTS, "lint_steps")
        no_sigpipe = types.SimpleNamespace(SIGINT=signal.SIGINT, SIG_DFL=signal.SIG_DFL)
        with patch.object(lint_steps, "signal", no_sigpipe), self.assertRaises(SystemExit) as exit_info:
            lint_steps.exit_with(lambda: 7)
        self.assertEqual(exit_info.exception.code, 7)
        saved_io = os.environ.get("PYTHONIOENCODING")
        try:
            with patch.object(lint_steps.sys, "stdout", None), patch.object(lint_steps.sys, "stderr", None):
                lint_steps.use_utf8_output()
        finally:
            if saved_io is None:
                os.environ.pop("PYTHONIOENCODING", None)
            else:
                os.environ["PYTHONIOENCODING"] = saved_io


class CoverageAndProfileBranchTests(unittest.TestCase):
    def test_prepare_target_ignores_bdd_directories(self):
        backend = import_module_from(SCRIPTS, "coverage_rust")
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "cov"
            (target / "debug" / "deps" / "bdd-dir").mkdir(parents=True)
            with patch.object(backend.lint_steps, "ROOT", Path(tmp)):
                backend.prepare_target({"CARGO_LLVM_COV_TARGET_DIR": "cov"})
            self.assertTrue((target / "debug" / "deps" / "bdd-dir").is_dir())

    def test_profile_windows_skips_attach_when_child_already_exited(self):
        profiler = import_module_from(SCRIPTS, "profile_windows")
        with tempfile.TemporaryDirectory() as tmp:
            capture = Path(tmp)
            session = capture / "profile.diagsession"
            calls = []

            def runner(cmd):
                calls.append(cmd)
                if "stop" in cmd:
                    session.write_bytes(b"ok")
                return subprocess.CompletedProcess(cmd, 0, "", "")

            child = MagicMock()
            child.poll.return_value = 0
            child.wait.return_value = 0
            rc, msg = profiler._collect_session("vsdiag", capture, "ffm.exe", [], tmp, runner, lambda _a, _b: child)
            self.assertEqual((rc, msg), (0, ""))
            self.assertFalse(any("update" in cmd for cmd in calls))


if __name__ == "__main__":
    unittest.main()
