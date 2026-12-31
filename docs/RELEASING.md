<!-- Purpose: How releases are built, signed and published. -->

# Releasing

[Русская версия](RELEASING.ru.md)

`.github/workflows/build.yml` builds `ffm` and `ffm-mcp` on every push to
`main` and keeps the archives as run artifacts for 14 days.
`.github/workflows/release.yml` builds the same way, signs the macOS files and
publishes a GitHub release.

## Make a release

1. Set `version` in `Cargo.toml`, merge it to `main`. The MCP server has its own
   version in `mcp/Cargo.toml`; change it (and `mcp/Cargo.lock`) when the
   server changes. `scripts/release_version.sh` prints both.
2. Write `docs/release-notes/<version>.md` with an `## English` and a
   `## Русский` section saying the same, and merge it too. The release shows
   this file, then a short footer in both languages, then the list of changes
   GitHub generates (in English). Publishing fails without the file.
3. Tag that commit and push the tag:

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

4. The workflow checks that the tag is `v` + the version in `Cargo.toml`,
   resolves one `Cargo.lock`, builds, signs, notarizes and publishes. A version
   with a `-` (for example `0.2.0-rc.1`) is published as a pre-release.

To try it without a tag, run **Actions → Release → Run workflow** (the workflow
file must be on the default branch):

| Mode         | Result                                                               |
| ------------ | -------------------------------------------------------------------- |
| `build-only` | Signed files as run artifacts, nothing is published                  |
| `draft`      | A draft release; its tag is created when you press **Publish** on it |

An existing release is never overwritten. A tag run that finds a draft for its
tag fails: publish or delete the draft first.

## What a release contains

| File                       | Contents                                             |
| -------------------------- | ---------------------------------------------------- |
| `…-linux-x86_64.tar.gz`    | Linux x86_64, built on Ubuntu 24.04 (glibc 2.39)     |
| `…-linux-aarch64.tar.gz`   | Linux arm64, built on Ubuntu 24.04 (glibc 2.39)      |
| `…-macos-universal.dmg`    | Apple silicon and Intel, macOS 11 or newer           |
| `…-macos-universal.tar.gz` | The same two programs without a disk image           |
| `…-windows-x86_64.zip`     | Windows x86_64                                       |
| `…-Cargo.lock`             | The dependency versions the binaries were built from |
| `SHA256SUMS`               | Checksums of the files above                         |

Each archive holds `ffm`, `ffm-mcp`, `README.md` and the `LICENSE*` files of the
repository, if there are any.

To rebuild a release, check out its tag, copy the attached lockfile to
`Cargo.lock` and run:

```bash
cargo build --release --locked --features ssh2/vendored-openssl --bin ffm
cargo build --release --locked --manifest-path mcp/Cargo.toml --bin ffm-mcp
```

The `ssh2/vendored-openssl` feature compiles OpenSSL (used for SFTP on Linux and
macOS) into `ffm`, so it does not depend on a copy installed on the machine.
`Cargo.toml` turns it on for macOS, so there it needs no flag, and the lockfile
records the version of `openssl-src` for every system.
The release binaries are built without the native Colorer engine (the editor
uses its built-in highlighter) and without the `s3` feature.

## Windows

The Windows files are **not code signed**: SmartScreen may warn on the first
start (**More info → Run anyway**). The programs need the Microsoft Visual C++
Redistributable.

## Signing and notarizing for macOS

Without the Apple secrets the workflow still succeeds, names the macOS files
`-unsigned` and says so in the run summary. With only some of the secrets it
fails.

### What to get from Apple

1. **Developer ID Application certificate** (the Account Holder can create it).
   In Xcode: **Settings → Accounts → Manage Certificates → + → Developer ID
   Application**. Or create a certificate signing request in Keychain Access
   and upload it at <https://developer.apple.com/account/resources/certificates>.
2. **Export it as `.p12`**: Keychain Access → **My Certificates** → the
   `Developer ID Application: …` entry → **Export**. Choose a strong password.
   The entry must include the private key.
3. **App Store Connect API key**: <https://appstoreconnect.apple.com> → **Users
   and Access → Integrations → App Store Connect API → Team Keys → +**, access
   **Developer**. Note the **Key ID** and the **Issuer ID** and download the
   `.p8` file (Apple offers it only once).
4. **Team ID**: <https://developer.apple.com/account> → **Membership details**.

### Secrets and variables

| Secret                            | Value                   |
| --------------------------------- | ----------------------- |
| `APPLE_DEVELOPER_ID_P12_BASE64`   | The `.p12` file, base64 |
| `APPLE_DEVELOPER_ID_P12_PASSWORD` | Its export password     |
| `APPLE_API_KEY_ID`                | Key ID of the API key   |
| `APPLE_API_ISSUER_ID`             | Issuer ID               |
| `APPLE_API_KEY_P8_BASE64`         | The `.p8` file, base64  |

| Variable                 | Value                                                                                          |
| ------------------------ | ---------------------------------------------------------------------------------------------- |
| `APPLE_TEAM_ID`          | Optional: fail if the certificate belongs to another team                                      |
| `APPLE_SIGNING_IDENTITY` | Optional: needed only if the `.p12` holds several identities                                   |
| `APPLE_BUNDLE_ID`        | Optional: prefix of the code signing identifiers; default `io.github.<owner>.funnyfilemanager` |

With the GitHub CLI, from a directory holding the two files (replace
`OWNER/REPO`; the commands without a pipe ask for the value):

```bash
base64 -i developer-id.p12 | gh secret set APPLE_DEVELOPER_ID_P12_BASE64 --repo OWNER/REPO
gh secret set APPLE_DEVELOPER_ID_P12_PASSWORD --repo OWNER/REPO
gh secret set APPLE_API_KEY_ID --repo OWNER/REPO
gh secret set APPLE_API_ISSUER_ID --repo OWNER/REPO
base64 -i AuthKey_KEYID.p8 | gh secret set APPLE_API_KEY_P8_BASE64 --repo OWNER/REPO
gh variable set APPLE_TEAM_ID --repo OWNER/REPO
gh variable set APPLE_BUNDLE_ID --repo OWNER/REPO
```

Keep the `.p12` and `.p8` files somewhere safe and out of the repository.

### Actions in a fork

`build.yml` runs on every push to `main`; in a private repository a minute of its
macOS job costs about ten times a Linux minute.

GitHub disables workflows in a new fork. Open the fork's **Actions** tab and
confirm that you want to enable them. Secrets and variables of the original
repository are not copied to forks.

## Check a downloaded disk image

```bash
shasum -a 256 -c SHA256SUMS --ignore-missing
spctl --assess --type open --context context:primary-signature --verbose=2 FunnyFileManager-*.dmg
xcrun stapler validate FunnyFileManager-*.dmg
```

A good image reports `accepted` and `source=Notarized Developer ID`. For the
programs inside it:

```bash
codesign --verify --strict --verbose=2 "/Volumes/FunnyFileManager 0.2.0/ffm"
codesign --display --verbose=2 "/Volumes/FunnyFileManager 0.2.0/ffm"
```

The second command shows your team in `TeamIdentifier` and `runtime` in
`flags`. A plain executable cannot carry a stapled ticket, so macOS asks Apple
about it when it first runs.

## Packaging on your own Mac

```bash
scripts/package_macos.sh target/release 0.2.0 dist
```

It signs when `MACOS_SIGN_IDENTITY` is set and notarizes when `NOTARY_KEY_FILE`,
`NOTARY_KEY_ID` and `NOTARY_ISSUER_ID` are set too; see the head of the script.
