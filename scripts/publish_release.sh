#!/usr/bin/env bash
# Purpose: Create the GitHub release from the packed files of one workflow run.
#
# Usage: scripts/publish_release.sh DIST_DIR VERSION MCP_VERSION tag|draft
# `tag` publishes a release for the existing tag vVERSION. `draft` creates a
# draft at GITHUB_SHA; its tag appears when the draft is published. An existing
# release is never changed. Needs GH_TOKEN and GH_REPO (and GITHUB_SHA for a
# draft). SHA256SUMS is written into DIST_DIR over everything in it.
# The release text is docs/release-notes/VERSION.md, then a footer in English
# and Russian, then the list of changes GitHub generates.
set -euo pipefail

if [ "$#" -ne 4 ] || { [ "$4" != "tag" ] && [ "$4" != "draft" ]; }; then
    printf 'Usage: %s DIST_DIR VERSION MCP_VERSION tag|draft\n' "$0" >&2
    exit 2
fi
dist="$1"
version="$2"
mcp_version="$3"
mode="$4"
tag="v$version"
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
notes="$root/docs/release-notes/$version.md"
if [ ! -f "$notes" ]; then
    printf '::error::Missing release notes docs/release-notes/%s.md\n' "$version" >&2
    exit 1
fi

if is_draft="$(gh release view "$tag" --json isDraft --jq .isDraft 2>/dev/null)"; then
    # Publishing a draft in the web UI creates the tag, which runs the
    # workflow again: that run has nothing left to do.
    if [ "$mode" = "tag" ] && [ "$is_draft" = "false" ]; then
        printf '::warning::Release %s already exists; it was not changed.\n' "$tag"
        exit 0
    fi
    printf '::error::Release %s already exists (draft: %s). Publish or delete it first.\n' "$tag" "$is_draft" >&2
    exit 1
fi

files=()
for file in "$dist"/*; do
    [ "${file##*/}" = "SHA256SUMS" ] || files+=("${file##*/}")
done
# sha256sum on Linux, shasum on macOS; both write the same format.
if command -v sha256sum >/dev/null; then
    (cd -- "$dist" && sha256sum -- "${files[@]}" >SHA256SUMS)
else
    (cd -- "$dist" && shasum -a 256 -- "${files[@]}" >SHA256SUMS)
fi

english="ffm $version, ffm-mcp $mcp_version. The Windows files are not code signed."
russian="ffm $version, ffm-mcp $mcp_version. Файлы для Windows не подписаны."
for file in "${files[@]}"; do
    case "$file" in
        *-unsigned.dmg)
            english="$english The macOS files are not signed or notarized."
            russian="$russian Файлы для macOS не подписаны и не прошли нотаризацию."
            ;;
    esac
done

options=(--title "FunnyFileManager $version" --notes-file - --generate-notes)
case "$version" in
    *-*) options+=(--prerelease) ;;
esac
if [ "$mode" = "draft" ]; then
    options+=(--draft --target "${GITHUB_SHA:?}")
else
    options+=(--verify-tag)
fi

{
    cat -- "$notes"
    printf '\n---\n\n%s\n\n%s\n\n' "$english" "$russian"
} | gh release create "$tag" "$dist"/* "${options[@]}"
