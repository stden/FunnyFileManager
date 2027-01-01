"""Exercise the UAC elevation helper's failure paths and script entry point with fake DLLs."""

import contextlib
import ctypes
import io
import runpy
import sys
import unittest
from types import SimpleNamespace
from unittest.mock import Mock, patch

from test_windows_python_reports import ROOT, load, windows_errors

ERROR = 1223  # The last Windows error that every failing fake reports.


def run_script(relative, dll=None):
    """Run a script as __main__ without arguments; answer its exit code, stdout and stderr."""
    out, err, code = io.StringIO(), io.StringIO(), None
    with patch.object(sys, "argv", [relative]), \
         patch.object(ctypes, "WinDLL", return_value=dll, create=True), \
         contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            runpy.run_path(str(ROOT / relative), run_name="__main__")
        except SystemExit as stop:
            code = stop.code
    return code, out.getvalue(), err.getvalue()


class ElevatedUpgradeFailureTests(unittest.TestCase):
    def setUp(self):
        self.module = load("failure_elevation", "src/ops/packages/elevated_upgrade.py")

    def elevate_failing(self, launch, wait=0):
        """Elevate through fakes where `launch` plays ShellExecuteExW; answer the kernel and the error text."""
        shell = SimpleNamespace(ShellExecuteExW=Mock(side_effect=launch))
        kernel = SimpleNamespace(WaitForSingleObject=Mock(return_value=wait), GetExitCodeProcess=Mock(),
                                 CloseHandle=Mock())
        with (
            patch.object(ctypes, "WinDLL", side_effect=[shell, kernel], create=True),
            windows_errors(ERROR),
            self.assertRaises(OSError) as raised,
        ):
            self.module.elevate("choco.exe", self.module.UPGRADE_ARGUMENTS)
        return kernel, str(raised.exception)

    def test_refused_uac_prompt_raises_the_windows_error_without_waiting(self):
        kernel, message = self.elevate_failing(lambda _info: 0)
        self.assertEqual(message, f"WinError {ERROR}")
        kernel.WaitForSingleObject.assert_not_called()

    def test_request_without_process_handle_raises_and_closes_nothing(self):
        kernel, message = self.elevate_failing(lambda _info: 1)
        self.assertEqual(message, "The UAC request returns no process handle.")
        kernel.CloseHandle.assert_not_called()

    def test_failed_wait_raises_without_reading_the_exit_code_and_closes_the_handle(self):
        def launch(pointer):
            pointer._obj.hProcess = 42
            return 1

        kernel, message = self.elevate_failing(launch, wait=0x102)
        self.assertEqual(message, f"WinError {ERROR}")
        kernel.GetExitCodeProcess.assert_not_called()
        kernel.CloseHandle.assert_called_once_with(42)

    def test_main_runs_the_discovered_executable_and_returns_its_exit_code(self):
        arguments = ["C:/choco.exe", "upgrade", "all", "-y"]
        with patch.object(self.module, "elevate", return_value=3010) as elevate:
            self.assertEqual(self.module.main(arguments), 3010)
            with patch.object(sys, "argv", ["elevated_upgrade.py", *arguments]):
                self.assertEqual(self.module.main(), 3010)
        self.assertEqual([call.args for call in elevate.call_args_list], [("C:/choco.exe", arguments[1:])] * 2)

    def test_main_reports_a_refusal_with_status_one(self):
        cases = {
            "requires the discovered Chocolatey executable": ([], None),
            "accepts only the fixed Chocolatey upgrade": (["choco.exe", "uninstall", "all"], None),
            "The operation was canceled by the user.": (["choco.exe", *self.module.UPGRADE_ARGUMENTS],
                                                         OSError("The operation was canceled by the user.")),
        }
        for message, (arguments, failure) in cases.items():
            with self.subTest(message), contextlib.redirect_stderr(io.StringIO()) as err, \
                 patch.object(self.module, "elevate", side_effect=failure) as elevate:
                self.assertEqual(self.module.main(arguments), 1)
            self.assertIn(message, err.getvalue())
            self.assertEqual(elevate.called, failure is not None)

    def test_script_without_arguments_exits_with_status_one(self):
        code, out, err = run_script("src/ops/packages/elevated_upgrade.py")
        self.assertEqual((code, out), (1, ""))
        self.assertEqual(err, "The elevated helper requires the discovered Chocolatey executable.\n")


if __name__ == "__main__":
    unittest.main()
