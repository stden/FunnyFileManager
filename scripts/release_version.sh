#!/usr/bin/env bash
# Purpose: Print the package versions and check a release tag against them.
#
# Usage: scripts/release_version.sh [TAG]
# Prints `ffm=VERSION` and `ffm_mcp=VERSION`. With TAG it fails unless TAG is
# `v` + the application's version. The MCP server is versioned on its own, so
# its version is reported but not compared with the tag.
set -euo pipefail

root="${FFM_RELEASE_ROOT:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)}"

# The `version` of the [package] table only: dependency tables have their own.
package_version() {
    awk -F'"' '
        /^\[/ { package = ($0 == "[package]") }
        package && /^version[[:space:]]*=/ { print $2; exit }
    ' "$1"
}

ffm="$(package_version "$root/Cargo.toml")"
ffm_mcp="$(package_version "$root/mcp/Cargo.toml")"
if [ -z "$ffm" ] || [ -z "$ffm_mcp" ]; then
    printf 'No [package] version in Cargo.toml or mcp/Cargo.toml\n' >&2
    exit 1
fi

if [ "$#" -gt 0 ] && [ "$1" != "v$ffm" ]; then
    printf 'Tag %s does not match version %s in Cargo.toml (expected v%s)\n' "$1" "$ffm" "$ffm" >&2
    exit 1
fi

printf 'ffm=%s\nffm_mcp=%s\n' "$ffm" "$ffm_mcp"
