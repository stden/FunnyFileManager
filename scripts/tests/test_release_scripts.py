"""Check the release scripts that name versions, pack files and publish them."""

import shutil
import tarfile
import unittest

from sandbox import SandboxTestCase

VERSION = "scripts/release_version.sh"
PACKAGE = "scripts/package_release.sh"
PUBLISH = "scripts/publish_release.sh"
MANIFEST = '[package]\nname = "x"\nversion = "{}"\n[dependencies.y]\nversion = "9.9.9"\n'


class VersionTests(SandboxTestCase):
    def setUp(self):
        super().setUp()
        self.sandbox.copy(VERSION)
        self.sandbox.write("Cargo.toml", MANIFEST.format("1.2.3"))
        self.sandbox.write("mcp/Cargo.toml", MANIFEST.format("0.4.0"))

    def version(self, *args):
        return self.sandbox.execute([self.sandbox.repo / VERSION, *args])

    def test_the_matching_tag_reports_both_versions(self):
        result = self.version("v1.2.3")
        self.assertEqual((result.returncode, result.stdout), (0, "ffm=1.2.3\nffm_mcp=0.4.0\n"))

    def test_another_tag_fails(self):
        result = self.version("v9.9.9")
        self.assertEqual((result.returncode, result.stdout), (1, ""))
        self.assertIn("expected v1.2.3", result.stderr)

    def test_a_manifest_without_a_version_fails(self):
        self.sandbox.write("mcp/Cargo.toml", "[package]\nname = \"x\"\n")
        self.assertEqual(self.version().returncode, 1)


class PackageTests(SandboxTestCase):
    def setUp(self):
        super().setUp()
        self.sandbox.copy(PACKAGE)
        self.sandbox.write("README.md", "readme\n")
        self.sandbox.write("bin/ffm", "ffm\n")
        self.sandbox.write("bin/ffm-mcp", "mcp\n")

    def test_a_tarball_holds_executables_readme_and_licence(self):
        self.sandbox.write("LICENSE", "text\n")
        result = self.sandbox.execute([self.sandbox.repo / PACKAGE, "bin", "1.2.3", "linux-x86_64", "dist"])
        self.assertEqual(result.returncode, 0, result.stderr)
        top = "FunnyFileManager-1.2.3-linux-x86_64"
        with tarfile.open(self.sandbox.repo / "dist" / f"{top}.tar.gz") as archive:
            files = {member.name: member.mode for member in archive.getmembers() if member.isfile()}
        self.assertEqual(sorted(files), [f"{top}/{name}" for name in ("LICENSE", "README.md", "ffm", "ffm-mcp")])
        self.assertEqual(files[f"{top}/ffm"] & 0o111, 0o111)

    def test_a_missing_binary_fails(self):
        (self.sandbox.repo / "bin/ffm-mcp").unlink()
        result = self.sandbox.execute([self.sandbox.repo / PACKAGE, "bin", "1.2.3", "linux-x86_64", "dist"])
        self.assertNotEqual(result.returncode, 0)


class PublishTests(SandboxTestCase):
    def setUp(self):
        super().setUp()
        if not (shutil.which("sha256sum", path="/usr/bin:/bin") or shutil.which("shasum", path="/usr/bin:/bin")):
            self.skipTest("no checksum tool")
        self.sandbox.copy(PUBLISH)
        self.sandbox.write("dist/a-unsigned.dmg", "a\n")
        self.sandbox.write("docs/release-notes/1.2.3.md", "## English\n")
        self.sandbox.write("docs/release-notes/1.2.3-rc.1.md", "## English\n")
        self.body = self.sandbox.repo / "body.md"

    def publish(self, version="1.2.3", mode="tag", existing=None):
        """Run the script; `existing` is the release's isDraft, None if absent."""
        view = "sys.exit(1)" if existing is None else f"print({existing!r}); sys.exit(0)"
        self.sandbox.fake("gh", effect=f"""
            if args[1] == 'view': {view}
            open({str(self.body)!r}, "w", encoding="utf-8").write(sys.stdin.read())
        """)
        return self.sandbox.execute(
            [self.sandbox.repo / PUBLISH, "dist", version, "0.4.0", mode],
            env={"GITHUB_SHA": "abc"},
        )

    def created(self):
        return [args for args in self.sandbox.args("gh") if args[1] == "create"]

    def test_a_tag_publishes_the_files_with_checksums(self):
        self.assertEqual(self.publish().returncode, 0)
        [args] = self.created()
        self.assertIn("dist/SHA256SUMS", args)
        self.assertIn("--verify-tag", args)
        self.assertNotIn("--draft", args)
        self.assertEqual(args[args.index("--notes-file") + 1], "-")
        body = self.body.read_text(encoding="utf-8")
        self.assertTrue(body.startswith("## English\n"), body)
        self.assertIn("The macOS files are not signed", body)
        self.assertIn("Файлы для macOS не подписаны", body)
        self.assertIn("  a-unsigned.dmg", (self.sandbox.repo / "dist/SHA256SUMS").read_text(encoding="utf-8"))

    def test_publishing_without_release_notes_fails(self):
        self.assertEqual(self.publish(version="2.0.0").returncode, 1)
        self.assertEqual(self.sandbox.args("gh"), [])

    def test_a_manual_run_drafts_a_prerelease(self):
        self.assertEqual(self.publish(version="1.2.3-rc.1", mode="draft").returncode, 0)
        [args] = self.created()
        for option in ("--draft", "--prerelease", "--target"):
            self.assertIn(option, args)

    def test_an_existing_release_is_never_replaced(self):
        for mode, existing, status in (("tag", "false", 0), ("tag", "true", 1), ("draft", "false", 1)):
            with self.subTest(mode=mode, existing=existing):
                self.assertEqual(self.publish(mode=mode, existing=existing).returncode, status)
                self.assertEqual(self.created(), [])


if __name__ == "__main__":
    unittest.main()
