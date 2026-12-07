"""Check the leftover cleanup: what it finds, what it deletes, and that a plain run deletes nothing."""

import contextlib
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

import cleanup_leftovers


class TempTreeTestCase(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def make_file(self, *parts, content="x"):
        path = self.root.joinpath(*parts)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
        return path


class FindLeftoversTests(TempTreeTestCase):
    def test_finds_caches_and_profile_files_at_any_depth(self):
        pycache = self.make_file("pkg", "__pycache__", "mod.pyc").parent
        ruff_cache = self.make_file(".ruff_cache", "CACHEDIR.TAG").parent
        pytest_cache = self.make_file(".pytest_cache", "README.md").parent
        profile = self.make_file("default_1_0_1.profraw")
        self.make_file("src", "main.rs")

        found = cleanup_leftovers.find_leftovers(self.root, include_target=False)

        self.assertEqual(found, sorted([pycache, ruff_cache, pytest_cache, profile]))

    def test_skips_git_and_target_unless_asked(self):
        self.make_file(".git", "__pycache__", "x.pyc")
        self.make_file("target", "debug", "app")

        self.assertEqual(cleanup_leftovers.find_leftovers(self.root, include_target=False), [])

    def test_includes_target_directory_when_asked(self):
        self.make_file("target", "debug", "app")

        found = cleanup_leftovers.find_leftovers(self.root, include_target=True)

        self.assertEqual(found, [self.root / "target"])

    def test_asking_for_target_without_one_adds_nothing(self):
        self.assertEqual(cleanup_leftovers.find_leftovers(self.root, include_target=True), [])


class RemoveTests(TempTreeTestCase):
    def test_removes_a_directory_tree_and_a_file(self):
        tree = self.make_file("__pycache__", "a.pyc").parent
        profile = self.make_file("run.profraw")

        cleanup_leftovers.remove(tree)
        cleanup_leftovers.remove(profile)

        self.assertFalse(tree.exists())
        self.assertFalse(profile.exists())

    def test_a_symlink_is_unlinked_and_its_target_kept(self):
        outside = self.make_file("outside", "keep.txt").parent
        link = self.root / "__pycache__"
        link.symlink_to(outside, target_is_directory=True)

        cleanup_leftovers.remove(link)

        self.assertFalse(os.path.lexists(link))
        self.assertTrue((outside / "keep.txt").exists())


class SizeTests(TempTreeTestCase):
    def test_a_file_reports_its_length(self):
        path = self.make_file("run.profraw", content="1234567")

        self.assertEqual(cleanup_leftovers.size_of(path), 7)

    def test_a_directory_sums_the_files_under_it(self):
        self.make_file("cache", "a.pyc", content="12345")
        self.make_file("cache", "sub", "b.pyc", content="123")

        self.assertEqual(cleanup_leftovers.size_of(self.root / "cache"), 8)


class HumanSizeTests(unittest.TestCase):
    def test_units_step_up_by_1024(self):
        cases = {
            0: "0.0 B",
            1536: "1.5 KiB",
            3 * 1024**3: "3.0 GiB",
            2 * 1024**4: "2.0 TiB",
        }
        for size, expected in cases.items():
            with self.subTest(size=size):
                self.assertEqual(cleanup_leftovers.human_size(size), expected)


class ScriptEntryTests(unittest.TestCase):
    def test_runs_as_a_script_and_prints_its_options(self):
        result = subprocess.run(
            [sys.executable, str(ROOT / "scripts" / "cleanup_leftovers.py"), "--help"],
            capture_output=True, text=True, check=False,
        )

        self.assertEqual(result.returncode, 0)
        self.assertIn("--apply", result.stdout)


class MainTests(TempTreeTestCase):
    def run_main(self, argv):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = cleanup_leftovers.main(argv, root=self.root)
        return code, output.getvalue()

    def test_a_plain_run_lists_the_leftovers_and_deletes_nothing(self):
        cache = self.make_file("__pycache__", "a.pyc").parent

        code, output = self.run_main([])

        self.assertEqual(code, 0)
        self.assertTrue(cache.exists())
        self.assertIn("__pycache__", output)
        self.assertIn("Dry run", output)

    def test_apply_deletes_the_leftovers(self):
        cache = self.make_file("__pycache__", "a.pyc").parent

        code, output = self.run_main(["--apply"])

        self.assertEqual(code, 0)
        self.assertFalse(cache.exists())
        self.assertIn("Deleted 1 paths", output)

    def test_target_is_only_touched_with_the_target_flag(self):
        self.make_file("target", "debug", "app")

        _, plain_output = self.run_main([])
        self.assertTrue((self.root / "target").exists())
        self.assertNotIn("target", plain_output)

        _, target_output = self.run_main(["--target", "--apply"])
        self.assertFalse((self.root / "target").exists())
        self.assertIn("target", target_output)


if __name__ == "__main__":
    unittest.main()
