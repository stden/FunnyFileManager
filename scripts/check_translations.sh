#!/bin/sh
# Purpose: Checks that each English document and its Russian pair have the same headings.
#
# Usage: sh scripts/check_translations.sh [ROOT]
set -u

cd "${1:-$(dirname "$0")/..}" || exit 1

# Documents kept in both languages. Any other X.ru.md is checked as well.
required="README.md CHANGELOG.md CONTRIBUTING.md SECURITY.md docs/user-guide.md"
status=0

fail() {
    echo "$1" >&2
    status=1
}

# Heading levels outside fenced code blocks, one per line.
levels() {
    awk '/^ *(```|~~~)/ { fenced = !fenced; next }
         !fenced && /^#+ / { print length($1) }' "$1"
}

for english in $required; do
    russian=${english%.md}.ru.md
    [ -f "$english" ] || fail "$english: missing"
    [ -f "$russian" ] || fail "$russian: missing"
done

for russian in $(git ls-files --cached --others --exclude-standard '*.ru.md'); do
    english=${russian%.ru.md}.md
    if [ ! -f "$english" ]; then
        fail "$russian: no English document $english"
    elif [ "$(levels "$english")" != "$(levels "$russian")" ]; then
        fail "$russian: headings differ from $english"
    fi
done

exit "$status"
