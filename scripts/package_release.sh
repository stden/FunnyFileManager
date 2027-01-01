#!/usr/bin/env bash
# Purpose: Pack the built binaries of one platform into a release archive.
#
# Usage: scripts/package_release.sh BIN_DIR VERSION PLATFORM OUT_DIR
# PLATFORM names the archive (linux-x86_64, macos-universal, windows-x86_64,
# ...). A windows-* platform gives a .zip of the .exe files, any other a
# .tar.gz. README.md and every LICENSE* file of the repository go along.
set -euo pipefail

if [ "$#" -ne 4 ]; then
    printf 'Usage: %s BIN_DIR VERSION PLATFORM OUT_DIR\n' "$0" >&2
    exit 2
fi
bin_dir="$1"
version="$2"
platform="$3"
out_dir="$4"
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

suffix=""
case "$platform" in
    windows-*) suffix=".exe" ;;
esac

name="FunnyFileManager-$version-$platform"
staging="$(mktemp -d)"
trap 'rm -rf -- "$staging"' EXIT
mkdir -p "$staging/$name" "$out_dir"
out_dir="$(cd -- "$out_dir" && pwd)"

for binary in ffm ffm-mcp; do
    cp -- "$bin_dir/$binary$suffix" "$staging/$name/"
    chmod 755 "$staging/$name/$binary$suffix"
done
cp -- "$root/README.md" "$staging/$name/"
for license in "$root"/LICENSE*; do
    if [ -f "$license" ]; then
        cp -- "$license" "$staging/$name/"
    fi
done

case "$platform" in
    windows-*)
        archive="$out_dir/$name.zip"
        rm -f -- "$archive"
        # Windows runners have 7-Zip but no zip; elsewhere it is the reverse.
        if command -v 7z >/dev/null; then
            (cd -- "$staging" && 7z a -bd -tzip "$archive" "$name" >/dev/null)
        else
            (cd -- "$staging" && zip -qr "$archive" "$name")
        fi
        ;;
    *)
        archive="$out_dir/$name.tar.gz"
        # COPYFILE_DISABLE keeps macOS tar from adding ._ metadata entries.
        COPYFILE_DISABLE=1 tar -czf "$archive" -C "$staging" "$name"
        ;;
esac
printf '%s\n' "$archive"
