"""Test scripts/lint_config.py: syntax, duplicate keys, whitespace, MSRV, and CLI."""

import io
import runpy
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import lint_config  # noqa: E402


class ConfigLintTests(unittest.TestCase):
    def test_tracked_config_files_discovers_repo_toml_and_json(self):
        files = lint_config.tracked_config_files()
        names = {path.relative_to(REPO).as_posix() for path in files}
        self.assertIn("Cargo.toml", names)
        self.assertIn(".mcp.json", names)

    def test_validate_file_checks_syntax_duplicate_keys_and_trailing_whitespace(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            good_toml = root / "ok.toml"
            good_json = root / "ok.json"
            bad_toml = root / "bad.toml"
            bad_json = root / "bad.json"
            dup_json = root / "dup.json"
            ws_toml = root / "ws.toml"
            ws_json = root / "ws.json"
            missing = root / "missing.json"
            good_toml.write_text("[package]\nname = 'ok'\n", encoding="utf-8")
            good_json.write_text('{"ok": true}\n', encoding="utf-8")
            bad_toml.write_text("[package\n", encoding="utf-8")
            bad_json.write_text("{bad}\n", encoding="utf-8")
            dup_json.write_text('{"a": 1, "a": 2}\n', encoding="utf-8")
            ws_toml.write_text("k = 1 \n", encoding="utf-8")
            ws_json.write_text('{"a": 1}\t\n', encoding="utf-8")

            self.assertIsNone(lint_config.validate_file(good_toml))
            self.assertIsNone(lint_config.validate_file(good_json))
            self.assertIn("bad.toml", lint_config.validate_file(bad_toml) or "")
            self.assertIn("bad.json", lint_config.validate_file(bad_json) or "")
            self.assertIn("duplicate JSON key", lint_config.validate_file(dup_json) or "")
            self.assertIn(f"{ws_toml}:1: trailing whitespace", lint_config.validate_file(ws_toml) or "")
            self.assertIn(f"{ws_json}:1: trailing whitespace", lint_config.validate_file(ws_json) or "")
            self.assertIn("missing.json", lint_config.validate_file(missing) or "")

    def test_check_msrv_validates_toolchain_channel_against_existing_crates(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.assertEqual(lint_config.check_msrv(root), [])

            toolchain = root / "rust-toolchain.toml"
            toolchain.write_text("[toolchain\n", encoding="utf-8")
            self.assertIn("rust-toolchain.toml", "\n".join(lint_config.check_msrv(root)))

            toolchain.write_text('[toolchain]\nchannel = "1.100.1"\n', encoding="utf-8")
            cargo = root / "Cargo.toml"
            cargo.write_text('[package]\nname = "a"\nrust-version = "1.100.1"\n', encoding="utf-8")
            (root / "mcp").mkdir()
            mcp_cargo = root / "mcp/Cargo.toml"
            mcp_cargo.write_text('[package]\nname = "b"\nrust-version = "1.99.0"\n', encoding="utf-8")
            errors = lint_config.check_msrv(root)
            self.assertEqual(len(errors), 1)
            self.assertIn("1.99.0", errors[0])

            mcp_cargo.write_text("[package\n", encoding="utf-8")
            self.assertIn("mcp", "\n".join(lint_config.check_msrv(root)))

            mcp_cargo.write_text('[package]\nname = "b"\nrust-version = "1.100.1"\n', encoding="utf-8")
            self.assertEqual(lint_config.check_msrv(root), [])

    def test_main_reports_counts_msrv_and_errors(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            good_toml = root / "a.toml"
            good_json = root / "b.json"
            bad_toml = root / "c.toml"
            good_toml.write_text("k = 1\n", encoding="utf-8")
            good_json.write_text("[1, 2]\n", encoding="utf-8")
            bad_toml.write_text("k =\n", encoding="utf-8")

            out, err = io.StringIO(), io.StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                status = lint_config.main([str(good_toml), str(good_json)])
            self.assertEqual((status, err.getvalue()), (0, ""))
            self.assertEqual(out.getvalue().strip(), "✓ config OK (1 TOML, 1 JSON files)")

            out, err = io.StringIO(), io.StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                status = lint_config.main([str(good_toml), str(bad_toml)])
            self.assertEqual(status, 1)
            self.assertIn("config:", err.getvalue())

            with (
                patch.object(lint_config, "tracked_config_files", return_value=[good_toml]),
                patch.object(lint_config, "check_msrv", return_value=["msrv drift"]) as msrv,
                redirect_stderr(io.StringIO()) as auto_err,
            ):
                self.assertEqual(lint_config.main([]), 1)
                msrv.assert_called_once_with()
                self.assertIn("msrv drift", auto_err.getvalue())

        empty_err = io.StringIO()
        with patch.object(lint_config, "tracked_config_files", return_value=[]), redirect_stderr(empty_err):
            self.assertEqual(lint_config.main([]), 1)
        self.assertIn("no TOML or JSON files found", empty_err.getvalue())

    def test_cli_entrypoint_exits_with_main_status(self):
        with tempfile.TemporaryDirectory() as directory:
            sample = Path(directory) / "ok.json"
            sample.write_text("{}\n", encoding="utf-8")
            out = io.StringIO()
            with (
                patch.object(sys, "argv", ["scripts/lint_config.py", str(sample)]),
                redirect_stdout(out),
                self.assertRaises(SystemExit) as stopped,
            ):
                runpy.run_path(str(REPO / "scripts/lint_config.py"), run_name="__main__")
        self.assertEqual(stopped.exception.code, 0)
        self.assertIn("0 TOML, 1 JSON files", out.getvalue())


if __name__ == "__main__":
    unittest.main()
