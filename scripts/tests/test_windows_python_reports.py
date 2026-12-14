"""Check the Windows elevation helper without live Windows API calls."""

import contextlib
import ctypes
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]


def load(name, relative):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@contextlib.contextmanager
def windows_errors(code):
    """Make the last Windows error `code` and ctypes.WinError an OSError that names it."""
    with patch.object(ctypes, "get_last_error", return_value=code, create=True), \
         patch.object(ctypes, "WinError", side_effect=lambda error: OSError(f"WinError {error}"), create=True):
        yield


class WindowsElevationTests(unittest.TestCase):
    def test_elevation_keeps_exact_manager_arguments_and_exit_code(self):
        helper = load("ffm_elevation", "src/ops/packages/elevated_upgrade.py")
        calls = []
        result = helper.run("C:/Program Files/choco.exe", list(helper.UPGRADE_ARGUMENTS),
                            lambda executable, args: calls.append((executable, args)) or 3010)
        self.assertEqual(result, 3010)
        self.assertEqual(calls, [("C:/Program Files/choco.exe", ["upgrade", "all", "-y"])])
        with self.assertRaises(ValueError):
            helper.run("choco.exe", ["uninstall", "all"], lambda *args: self.fail("must not elevate"))


if __name__ == "__main__":
    unittest.main()
