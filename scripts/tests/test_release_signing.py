"""Check the macOS signing scripts against fake Apple tools: no real keychain."""

import base64
import unittest

from sandbox import SandboxTestCase

KEYCHAIN = "scripts/macos_keychain.sh"
PACKAGE = "scripts/package_macos.sh"
SECRETS = {
    "APPLE_DEVELOPER_ID_P12_BASE64": base64.b64encode(b"p12").decode(),
    "APPLE_DEVELOPER_ID_P12_PASSWORD": "example",
    "APPLE_API_KEY_ID": "KEYID",
    "APPLE_API_ISSUER_ID": "ISSUER",
    "APPLE_API_KEY_P8_BASE64": base64.b64encode(b"p8").decode(),
}
FIND_IDENTITY = """
if args[0] == "find-identity":
    print('  1) ABCDEF "Developer ID Application: Example (TEAM)"')
"""


class KeychainTests(SandboxTestCase):
    def setUp(self):
        super().setUp()
        self.sandbox.copy(KEYCHAIN)
        self.sandbox.fake("security", effect=FIND_IDENTITY)
        self.github_env = self.sandbox.write("github_env")

    def keychain(self, mode, secrets):
        env = {"RUNNER_TEMP": str(self.sandbox.tmp), "GITHUB_ENV": str(self.github_env), **secrets}
        return self.sandbox.execute([self.sandbox.repo / KEYCHAIN, mode], env=env)

    def test_without_secrets_nothing_happens(self):
        result = self.keychain("import", {})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.sandbox.calls("security"), [])
        self.assertEqual(self.github_env.read_text(encoding="utf-8"), "")

    def test_a_partial_set_of_secrets_fails_and_names_the_missing_one(self):
        secrets = {name: value for name, value in SECRETS.items() if name != "APPLE_API_KEY_ID"}
        result = self.keychain("import", secrets)
        self.assertEqual(result.returncode, 1)
        self.assertIn("APPLE_API_KEY_ID", result.stderr)
        self.assertEqual(self.sandbox.calls("security"), [])

    def test_all_secrets_give_an_identity_and_delete_removes_the_keys(self):
        result = self.keychain("import", SECRETS)
        self.assertEqual(result.returncode, 0, result.stderr)
        written = self.github_env.read_text(encoding="utf-8")
        self.assertIn("MACOS_SIGN_IDENTITY=ABCDEF\n", written)
        self.assertFalse((self.sandbox.tmp / "ffm-signing.p12").exists())
        self.assertTrue((self.sandbox.tmp / "ffm-notary.p8").exists())
        self.assertEqual(self.keychain("delete", {}).returncode, 0)
        self.assertFalse((self.sandbox.tmp / "ffm-notary.p8").exists())


class PackageMacosTests(SandboxTestCase):
    def setUp(self):
        super().setUp()
        for script in (PACKAGE, "scripts/package_release.sh"):
            self.sandbox.copy(script)
        for name in ("README.md", "bin/ffm", "bin/ffm-mcp"):
            self.sandbox.write(name, "x\n")
        self.sandbox.fake("codesign")
        self.sandbox.fake("spctl")
        self.sandbox.fake("hdiutil", effect="open(args[-1], 'w').close()")

    def package(self, notary="Accepted", **env):
        self.sandbox.fake("xcrun")
        self.sandbox.fake("plutil", stdout=notary)
        return self.sandbox.execute([self.sandbox.repo / PACKAGE, "bin", "1.2.3", "dist"], env=env)

    def names(self):
        return sorted(path.name for path in (self.sandbox.repo / "dist").iterdir())

    def test_without_an_identity_nothing_is_signed(self):
        self.assertEqual(self.package().returncode, 0)
        stem = "FunnyFileManager-1.2.3-macos-universal-unsigned"
        self.assertEqual(self.names(), [f"{stem}.dmg", f"{stem}.tar.gz"])
        self.assertEqual(self.sandbox.calls("codesign") + self.sandbox.calls("xcrun"), [])

    def test_a_signed_build_is_notarized_and_stapled(self):
        result = self.package(MACOS_SIGN_IDENTITY="id", NOTARY_KEY_FILE="k", NOTARY_KEY_ID="i", NOTARY_ISSUER_ID="u")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("FunnyFileManager-1.2.3-macos-universal.dmg", self.names())
        signed = [args for args in self.sandbox.args("codesign") if "--sign" in args]
        self.assertEqual(len(signed), 3)
        self.assertEqual(["runtime" in args for args in signed], [True, True, False])
        self.assertEqual([args[1] for args in self.sandbox.args("xcrun")], ["submit", "staple", "validate"])

    def test_a_rejected_notarization_fails(self):
        result = self.package(
            notary="Invalid", MACOS_SIGN_IDENTITY="id", NOTARY_KEY_FILE="k", NOTARY_KEY_ID="i", NOTARY_ISSUER_ID="u"
        )
        self.assertEqual(result.returncode, 1)
        self.assertNotIn("staple", [args[1] for args in self.sandbox.args("xcrun")])


if __name__ == "__main__":
    unittest.main()
