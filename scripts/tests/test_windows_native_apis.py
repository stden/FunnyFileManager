"""Exercise the Windows elevation adapter with fake DLL functions and process handles."""

import ctypes
import unittest
from types import SimpleNamespace
from unittest.mock import Mock, patch

from test_windows_python_reports import load


class NativeApiTests(unittest.TestCase):
    def test_uac_waits_returns_status_and_always_closes_its_handle(self):
        module = load("native_elevation", "src/ops/packages/elevated_upgrade.py")

        def launch(pointer):
            info = pointer._obj
            self.assertEqual(info.lpVerb, "runas")
            self.assertEqual(info.lpFile, "C:/with spaces/choco.exe")
            self.assertEqual(info.lpParameters, "upgrade all -y")
            info.hProcess = 42
            return 1

        def code(_handle, result):
            result._obj.value = 3010
            return 1

        shell = SimpleNamespace(ShellExecuteExW=Mock(side_effect=launch))
        kernel = SimpleNamespace(WaitForSingleObject=Mock(return_value=0), GetExitCodeProcess=Mock(side_effect=code),
                                 CloseHandle=Mock())
        with patch.object(ctypes, "WinDLL", side_effect=[shell, kernel], create=True):
            self.assertEqual(module.elevate("C:/with spaces/choco.exe", module.UPGRADE_ARGUMENTS), 3010)
        kernel.CloseHandle.assert_called_once_with(42)
        kernel.GetExitCodeProcess.side_effect = None
        kernel.GetExitCodeProcess.return_value = 0
        with (
            patch.object(ctypes, "WinDLL", side_effect=[shell, kernel], create=True),
            patch.object(ctypes, "get_last_error", return_value=5, create=True),
            patch.object(ctypes, "WinError", side_effect=lambda error: OSError(str(error)), create=True),
            self.assertRaises(OSError),
        ):
            module.elevate("C:/with spaces/choco.exe", module.UPGRADE_ARGUMENTS)
        self.assertEqual(kernel.CloseHandle.call_count, 2)


if __name__ == "__main__":
    unittest.main()
