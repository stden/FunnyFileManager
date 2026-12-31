#!/bin/sh
# Purpose: Renders every README screenshot from the program's own UI code.
#
# Usage: sh scripts/screenshots.sh [DIRECTORY]   (default: docs/screenshots)
# Run as a regular user like CI. The prompt shows # for root and $ for other users.
set -eu

directory=${1:-docs/screenshots}
cd "$(dirname "$0")/.."

# Without default features: a Colorer library installed on the machine would
# change the highlighting.
render() {
    cargo run --quiet --no-default-features --example "$1" -- "$2"
}

render readme_snapshots "$directory"
render editor_snapshot "$directory/editor-dotenv-selection.svg"
render wsl_snapshot "$directory/wsl-manager.svg"
