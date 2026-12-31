#!/usr/bin/env bash
# Purpose: Verify all Lean 4 formal proofs build with zero forbidden placeholders.
set -euo pipefail

export PATH="$HOME/.elan/bin:$PATH"

if ! command -v lake >/dev/null 2>&1; then
  echo "Install elan (https://elan.lean-lang.org) to run the Lean 4 proofs." >&2
  exit 1
fi

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
lean_dir="$repo_root/formal/lean"

if grep -rnE '\b(sorry|axiom|admit)\b' "$lean_dir/FunnyFileManager" "$lean_dir/FunnyFileManager.lean"; then
  echo "Lean proof check failed: forbidden keyword found." >&2
  exit 1
fi

cd "$lean_dir"
exec lake build
