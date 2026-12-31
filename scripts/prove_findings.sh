#!/usr/bin/env bash
# Purpose: Prove review findings: each test fails before its fix and passes after.
#
# Usage: scripts/prove_findings.sh MANIFEST CRATE_DIR OS [ID,ID,...]
#
# MANIFEST is .github/review-findings.json. Every entry names a branch that
# holds exactly two commits on top of main: a test, then the fix. The script
# takes the entries of CRATE_DIR that list OS (ubuntu, macos or windows) and,
# for each, runs the entry's test command on both commits in one separate
# worktree, so later entries reuse the build of earlier ones.
#
# An entry is proven when, on the first commit, the tests compile and the run
# ends in `test result: FAILED`, and on the second commit the run succeeds with
# at least one test executed. A Markdown table of the results goes to
# GITHUB_STEP_SUMMARY, or to standard output without it. The exit status is 1
# when any entry is not proven.
#
# Environment: PROVE_MAIN names the base (default origin/main), PROVE_WORKTREE
# the directory of the worktree (default: a new temporary directory).
set -euo pipefail

if [ "$#" -lt 3 ] || [ "$#" -gt 4 ]; then
    printf 'Usage: %s MANIFEST CRATE_DIR OS [ID,ID,...]\n' "$0" >&2
    exit 2
fi
manifest="$(cd -- "$(dirname -- "$1")" && pwd)/$(basename -- "$1")"
crate_dir="$2"
os="$3"
only="${4:-}"
root="$(git rev-parse --show-toplevel)"
main="${PROVE_MAIN:-origin/main}"
work="${PROVE_WORKTREE:-$(mktemp -d)/proofs}"
logs="$(mktemp -d)"
summary="${GITHUB_STEP_SUMMARY:-/dev/stdout}"

main_commit="$(git -C "$root" rev-parse --verify --quiet "$main^{commit}")" || {
    printf 'The base %s is not a known commit\n' "$main" >&2
    exit 2
}

# The commit of BRANCH: a local branch, else fetched with the two commits and
# their base.
branch_commit() {
    local branch="$1"
    if ! git -C "$root" rev-parse --verify --quiet "refs/heads/$branch^{commit}"; then
        git -C "$root" fetch --quiet --depth 3 origin \
            "+refs/heads/$branch:refs/remotes/origin/$branch" >&2
        git -C "$root" rev-parse --verify --quiet "refs/remotes/origin/$branch^{commit}"
    fi
}

# Put COMMIT into the worktree, creating the worktree on first use.
enter() {
    local commit="$1"
    if [ -d "$work" ]; then
        git -C "$work" checkout --quiet --detach "$commit"
    else
        git -C "$root" worktree add --quiet --detach "$work" "$commit"
    fi
    # The application's Cargo.lock is not tracked; resolve it once.
    if [ ! -f "$work/$crate_dir/Cargo.lock" ]; then
        (cd -- "$work/$crate_dir" && cargo generate-lockfile)
    fi
}

# Record why the current entry is not proven.
refuse() {
    printf '%s\n' "$1" >"$reason_file"
    return 1
}

# Run COMMAND in the crate directory of the worktree, keeping the output in LOG.
run_in_crate() {
    local log="$1" command="$2" status=0
    (cd -- "$work/$crate_dir" && bash -c "$command") >"$log" 2>&1 || status=$?
    cat -- "$log"
    return "$status"
}

# Check one entry; returns 1 with a recorded reason when it is not proven.
prove() {
    local id="$1" branch="$2" command="$3" fix
    if ! [[ "$command" =~ ^cargo\ test\ [A-Za-z0-9_:=,./\ -]+$ ]]; then
        refuse "the test command is not a plain cargo test call"
        return 1
    fi
    if ! fix="$(branch_commit "$branch")"; then
        refuse "the branch does not exist"
        return 1
    fi
    if [ "$(git -C "$root" rev-parse --verify --quiet "$fix~2^{commit}")" != "$main_commit" ]; then
        refuse "the branch is not two commits on top of $main"
        return 1
    fi

    if ! enter "$fix~1"; then
        refuse "the commit with the test cannot be checked out"
        return 1
    fi
    if ! run_in_crate "$logs/$id.build.log" "${command/cargo test/cargo test --no-run}"; then
        refuse "the tests do not compile before the fix"
        return 1
    fi
    if run_in_crate "$logs/$id.before.log" "$command"; then
        refuse "the test passes before the fix"
        return 1
    fi
    if ! grep -q 'test result: FAILED' "$logs/$id.before.log"; then
        refuse "the run failed before the fix without a failing test"
        return 1
    fi

    if ! enter "$fix"; then
        refuse "the commit with the fix cannot be checked out"
        return 1
    fi
    if ! run_in_crate "$logs/$id.after.log" "$command"; then
        refuse "the test fails after the fix"
        return 1
    fi
    if ! grep -Eq 'test result: ok\. [1-9][0-9]* passed' "$logs/$id.after.log"; then
        refuse "no test ran after the fix"
        return 1
    fi
}

# Markdown table cell: no line breaks, no column separators.
cell() {
    tr '\n' ' ' | sed -e 's/|/\\|/g' -e 's/ *$//'
}

{
    printf '### Review findings: %s on %s\n\n' "$crate_dir" "$os"
    printf '| Finding | Branch | Fails before the fix | Passes after the fix | Result |\n'
    printf '| --- | --- | --- | --- | --- |\n'
} >>"$summary"

total=0
bad=0
while IFS=$'\t' read -r id branch command title; do
    total=$((total + 1))
    safe_id="${id//[^A-Za-z0-9_.-]/_}"
    reason_file="$logs/$safe_id.reason"
    before="none"
    after="none"
    printf '::group::%s %s\n' "$id" "$branch"
    if prove "$safe_id" "$branch" "$command"; then
        verdict="proven"
        before="$(grep -E '^test .* \.\.\. FAILED$' "$logs/$safe_id.before.log" |
            sed -e 's/^test //' -e 's/ \.\.\. FAILED$//' | head -n 5 | cell)"
        after="$(grep -E '^test result: ok\. [1-9]' "$logs/$safe_id.after.log" |
            sed -E 's/^test result: ok\. ([0-9]+ passed).*/\1/' | head -n 3 | cell)"
    else
        verdict="NOT PROVEN: $(cell <"$reason_file")"
        bad=$((bad + 1))
    fi
    printf '::endgroup::\n'
    if [ "$verdict" != "proven" ]; then
        printf '::error::%s (%s): %s\n' "$id" "$branch" "$(cat -- "$reason_file")"
    fi
    printf '| %s: %s | %s | %s | %s | %s |\n' \
        "$(printf '%s' "$id" | cell)" "$(printf '%s' "$title" | cell)" "$branch" \
        "$before" "$after" "$verdict" >>"$summary"
done < <(jq -r --arg dir "$crate_dir" --arg os "$os" --arg only "$only" '
    ($only | split(",") | map(select(. != ""))) as $ids
    | .[]
    | select(.crate_dir == $dir and (.os | index($os)))
    | select(($ids | length) == 0 or (.id as $id | $ids | index($id)))
    | [.id, .branch, .test_command, .title] | @tsv' "$manifest")

printf '\n%s of %s findings proven.\n' "$((total - bad))" "$total" >>"$summary"
if [ -d "$work" ] && [ -z "${PROVE_WORKTREE:-}" ]; then
    git -C "$root" worktree remove --force "$work"
fi
[ "$bad" -eq 0 ]
