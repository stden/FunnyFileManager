#!/usr/bin/env bash
# Purpose: Load the macOS signing secrets into a temporary keychain on a runner.
#
# Usage: scripts/macos_keychain.sh import|delete
# Both need RUNNER_TEMP; `import` also GITHUB_ENV. `import` reads the secrets
# APPLE_DEVELOPER_ID_P12_BASE64, APPLE_DEVELOPER_ID_P12_PASSWORD,
# APPLE_API_KEY_ID, APPLE_API_ISSUER_ID, APPLE_API_KEY_P8_BASE64 and the
# optional APPLE_SIGNING_IDENTITY. With none of the secrets it does nothing and
# the build stays unsigned; with only some of them it fails. `delete` removes
# the keychain and the key files and succeeds when there is nothing to remove.
# For CI: it changes the keychain search list of the account it runs under.
set -euo pipefail

: "${RUNNER_TEMP:?}"
keychain="$RUNNER_TEMP/ffm-signing.keychain-db"
p12="$RUNNER_TEMP/ffm-signing.p12"
p8="$RUNNER_TEMP/ffm-notary.p8"

delete() {
    rm -f -- "$p12" "$p8"
    if [ -f "$keychain" ]; then
        security delete-keychain "$keychain"
    fi
}

import() {
    : "${GITHUB_ENV:?}"
    local name missing=() present=0
    for name in APPLE_DEVELOPER_ID_P12_BASE64 APPLE_DEVELOPER_ID_P12_PASSWORD \
        APPLE_API_KEY_ID APPLE_API_ISSUER_ID APPLE_API_KEY_P8_BASE64; do
        if [ -n "${!name:-}" ]; then
            present=$((present + 1))
        else
            missing+=("$name")
        fi
    done
    if [ "$present" -eq 0 ]; then
        printf 'No Apple secrets: the macOS files will not be signed.\n'
        return 0
    fi
    if [ "${#missing[@]}" -gt 0 ]; then
        printf '::error::Signing is half configured; missing secrets: %s\n' "${missing[*]}" >&2
        return 1
    fi

    umask 077
    local password identity
    password="$(openssl rand -hex 24)"
    printf '::add-mask::%s\n' "$password"
    printf '%s' "$APPLE_DEVELOPER_ID_P12_BASE64" | base64 --decode >"$p12"
    printf '%s' "$APPLE_API_KEY_P8_BASE64" | base64 --decode >"$p8"

    security create-keychain -p "$password" "$keychain"
    security set-keychain-settings -lut 21600 "$keychain"
    security unlock-keychain -p "$password" "$keychain"
    security import "$p12" -k "$keychain" -f pkcs12 \
        -P "$APPLE_DEVELOPER_ID_P12_PASSWORD" -T /usr/bin/codesign
    rm -f -- "$p12"
    security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
    # codesign finds the certificate chain only through the search list.
    security list-keychains -d user -s "$keychain" \
        "$(security default-keychain -d user | sed -e 's/^ *"//' -e 's/"$//')"

    identity="${APPLE_SIGNING_IDENTITY:-}"
    if [ -z "$identity" ]; then
        identity="$(security find-identity -v -p codesigning "$keychain" |
            awk '/"Developer ID Application: / { print $2 }')"
        if [ "$(printf '%s' "$identity" | grep -c .)" -ne 1 ]; then
            printf '::error::Expected one Developer ID Application identity in the .p12; set APPLE_SIGNING_IDENTITY\n' >&2
            return 1
        fi
    fi

    {
        printf 'MACOS_SIGN_IDENTITY=%s\n' "$identity"
        printf 'MACOS_KEYCHAIN=%s\n' "$keychain"
        printf 'NOTARY_KEY_FILE=%s\n' "$p8"
        printf 'NOTARY_KEY_ID=%s\n' "$APPLE_API_KEY_ID"
        printf 'NOTARY_ISSUER_ID=%s\n' "$APPLE_API_ISSUER_ID"
    } >>"$GITHUB_ENV"
}

case "${1:-}" in
    import) import ;;
    delete) delete ;;
    *)
        printf 'Usage: %s import|delete\n' "$0" >&2
        exit 2
        ;;
esac
