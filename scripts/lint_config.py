#!/usr/bin/env python3
"""Validate tracked TOML and JSON configuration files and crate MSRV consistency."""

import json
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MSRV_MANIFESTS = ("Cargo.toml", "mcp/Cargo.toml", "colorer-sys/Cargo.toml")


def _reject_duplicate_keys(pairs: list[tuple[str, object]]) -> dict[str, object]:
    """Raise ValueError when a JSON object defines the same key more than once."""
    seen: dict[str, object] = {}
    for key, value in pairs:
        if key in seen:
            raise ValueError(f"duplicate JSON key: {key!r}")
        seen[key] = value
    return seen


def tracked_config_files(root: Path = ROOT) -> list[Path]:
    """Return repository TOML and JSON paths that are tracked or non-ignored."""
    result = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", "*.toml", "*.json"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    )
    return [root / name for name in result.stdout.split("\0") if name and (root / name).is_file()]


def validate_file(path: Path) -> str | None:
    """Return an error if `path` has invalid syntax, duplicate JSON keys, or trailing whitespace."""
    try:
        text = path.read_text(encoding="utf-8")
        if path.suffix.lower() == ".toml":
            tomllib.loads(text)
        else:
            json.loads(text, object_pairs_hook=_reject_duplicate_keys)
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, ValueError) as error:
        return f"{path}: {error}"
    for lineno, line in enumerate(text.splitlines(), start=1):
        if line.endswith((" ", "\t")):
            return f"{path}:{lineno}: trailing whitespace"
    return None


def _toml_field(path: Path, section: str, key: str) -> tuple[object, str | None]:
    """Read `path[section][key]` or return a formatted read/parse error."""
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        return None, f"{path}: {error}"
    section_data = data.get(section)
    value = section_data.get(key) if isinstance(section_data, dict) else None
    return value, None


def check_msrv(root: Path = ROOT) -> list[str]:
    """Verify every existing crate's `package.rust-version` matches `rust-toolchain.toml`."""
    toolchain = root / "rust-toolchain.toml"
    if not toolchain.is_file():
        return []
    channel, err = _toml_field(toolchain, "toolchain", "channel")
    if err is not None:
        return [err]
    errors: list[str] = []
    for rel in MSRV_MANIFESTS:
        manifest = root / rel
        if not manifest.is_file():
            continue
        rust_version, err = _toml_field(manifest, "package", "rust-version")
        if err is not None:
            errors.append(err)
        elif rust_version != channel:
            errors.append(
                f"{manifest}: rust-version {rust_version!r} != toolchain channel {channel!r}"
            )
    return errors


def _report_result(paths: list[Path], errors: list[str]) -> int:
    """Print validation failures or summary counts and return the exit status."""
    for error in errors:
        print(f"config: {error}", file=sys.stderr)
    if errors:
        return 1
    toml_count = sum(path.suffix.lower() == ".toml" for path in paths)
    print(f"✓ config OK ({toml_count} TOML, {len(paths) - toml_count} JSON files)")
    return 0


def main(argv: list[str] | None = None) -> int:
    """Validate explicit paths or every discovered TOML/JSON config file plus MSRV."""
    args = sys.argv[1:] if argv is None else argv
    paths = [Path(arg) for arg in args] if args else tracked_config_files()
    if not paths:
        print("config: no TOML or JSON files found", file=sys.stderr)
        return 1
    errors = [error for path in paths if (error := validate_file(path)) is not None]
    if not args:
        errors.extend(check_msrv())
    return _report_result(paths, errors)


if __name__ == "__main__":
    sys.exit(main())
