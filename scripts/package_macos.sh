#!/usr/bin/env bash
# Purpose: Sign, notarize and pack the universal macOS binaries (dmg, tar.gz).
#
# Usage: scripts/package_macos.sh BIN_DIR VERSION OUT_DIR
# BIN_DIR holds the universal `ffm` and `ffm-mcp`; it is not modified.
#
# Everything about signing comes from the environment and is optional:
#   MACOS_SIGN_IDENTITY  "Developer ID Application: ..." name or SHA-1 hash
#   MACOS_KEYCHAIN       keychain holding it (default: the search list)
#   APPLE_BUNDLE_ID      prefix of the code signing identifiers
#   APPLE_TEAM_ID        fail unless the signature carries this team
#   NOTARY_KEY_FILE, NOTARY_KEY_ID, NOTARY_ISSUER_ID
#                        App Store Connect API key (.p8); notarizes the dmg
# Without an identity the files are named -unsigned; signed but without a
# notary key, -unnotarized.
set -euo pipefail

if [ "$#" -ne 3 ]; then
    printf 'Usage: %s BIN_DIR VERSION OUT_DIR\n' "$0" >&2
    exit 2
fi
bin_dir="$1"
version="$2"
out_dir="$3"
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

identity="${MACOS_SIGN_IDENTITY:-}"
bundle_id="${APPLE_BUNDLE_ID:-io.github.funnyfilemanager}"
platform="macos-universal"
if [ -z "$identity" ]; then
    platform="$platform-unsigned"
elif [ -z "${NOTARY_KEY_FILE:-}" ]; then
    platform="$platform-unnotarized"
fi

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$work/bin" "$work/dmg" "$out_dir"
out_dir="$(cd -- "$out_dir" && pwd)"
dmg="$out_dir/FunnyFileManager-$version-$platform.dmg"

sign() { # FILE IDENTIFIER [codesign options]
    local file="$1" identifier="$2"
    shift 2
    codesign --force --timestamp --sign "$identity" --identifier "$identifier" \
        ${MACOS_KEYCHAIN:+--keychain "$MACOS_KEYCHAIN"} "$@" "$file"
    codesign --verify --strict --verbose=2 "$file"
    if [ -n "${APPLE_TEAM_ID:-}" ]; then
        local signature
        signature="$(codesign --display --verbose=2 "$file" 2>&1)"
        if ! grep -Fqx "TeamIdentifier=$APPLE_TEAM_ID" <<<"$signature"; then
            printf 'The signing certificate does not belong to team APPLE_TEAM_ID\n' >&2
            exit 1
        fi
    fi
}

for binary in ffm ffm-mcp; do
    cp -- "$bin_dir/$binary" "$work/bin/"
    chmod 755 "$work/bin/$binary"
    if [ -n "$identity" ]; then
        sign "$work/bin/$binary" "$bundle_id.$binary" --options runtime
    fi
done

"$root/scripts/package_release.sh" "$work/bin" "$version" "$platform" "$out_dir"

cp -- "$work/bin/ffm" "$work/bin/ffm-mcp" "$root/README.md" "$work/dmg/"
for license in "$root"/LICENSE*; do
    if [ -f "$license" ]; then
        cp -- "$license" "$work/dmg/"
    fi
done
cat >"$work/dmg/INSTALL.txt" <<'EOF'
FunnyFileManager is a terminal program. Copy the two executables into a
directory that is in your PATH, for example:

    sudo mkdir -p /usr/local/bin
    sudo cp "/Volumes/<this volume>/ffm" "/Volumes/<this volume>/ffm-mcp" /usr/local/bin/

Then run `ffm` in Terminal. `ffm-mcp` is the MCP server for AI tools.

FunnyFileManager работает в терминале. Скопируйте оба исполняемых файла
командами выше в каталог из PATH и запустите `ffm` в Terminal. `ffm-mcp` —
MCP-сервер для инструментов на основе ИИ.
EOF
if [ -z "$identity" ]; then
    cat >>"$work/dmg/INSTALL.txt" <<'EOF'

This build is NOT signed by a Developer ID, so macOS blocks it after a
download. If you trust where it came from, remove the quarantine mark:

    sudo xattr -d com.apple.quarantine /usr/local/bin/ffm /usr/local/bin/ffm-mcp

Эта сборка НЕ подписана сертификатом Developer ID, поэтому macOS блокирует её
после скачивания. Если вы доверяете источнику, уберите отметку карантина
командой выше.
EOF
fi

hdiutil create -quiet -ov -fs HFS+ -format UDZO \
    -volname "FunnyFileManager $version" -srcfolder "$work/dmg" "$dmg"

if [ -n "$identity" ]; then
    sign "$dmg" "$bundle_id.dmg"
fi

if [ -n "$identity" ] && [ -n "${NOTARY_KEY_FILE:-}" ]; then
    notary=(--key "$NOTARY_KEY_FILE" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER_ID")
    # notarytool itself waits for Apple's verdict; the single deadline is there
    # because the service sends no event when a submission is stuck.
    xcrun notarytool submit "$dmg" "${notary[@]}" --wait --timeout 30m \
        --output-format json >"$work/notary.json" || true
    status="$(plutil -extract status raw -o - "$work/notary.json" || true)"
    if [ "$status" != "Accepted" ]; then
        printf 'Notarization failed with status "%s"\n' "$status" >&2
        cat "$work/notary.json" >&2
        submission="$(plutil -extract id raw -o - "$work/notary.json" || true)"
        if [ -n "$submission" ]; then
            xcrun notarytool log "$submission" "${notary[@]}" >&2 || true
        fi
        exit 1
    fi
    xcrun stapler staple "$dmg"
    xcrun stapler validate "$dmg"
    spctl --assess --type open --context context:primary-signature --verbose=2 "$dmg"
fi

if [ "$platform" != "macos-universal" ]; then
    warning="The macOS files of this run are ${platform#macos-universal-}: macOS will block them after a download."
    printf '::warning::%s\n' "$warning"
    if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
        printf '### Warning\n\n%s\n' "$warning" >>"$GITHUB_STEP_SUMMARY"
    fi
fi
printf '%s\n' "$dmg"
