"""Delete regenerable leftovers from the project tree: caches and coverage profiles.

A plain run only lists them with their sizes. `--apply` deletes them.
`--target` adds cargo's target/ directory: the largest leftover, but the
slowest to rebuild. `.git` and nested target/ directories are never touched.
"""

import argparse
import fnmatch
import os
import shutil
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[1]
TARGET_DIR_NAME = "target"
CACHE_DIR_NAMES = frozenset({"__pycache__", ".pytest_cache", ".ruff_cache"})
PROFILE_FILE_PATTERN = "*.profraw"
NEVER_WALKED_DIR_NAMES = frozenset({".git", TARGET_DIR_NAME}) | CACHE_DIR_NAMES
UNITS = ("B", "KiB", "MiB", "GiB", "TiB")


def find_leftovers(root: Path, include_target: bool) -> list[Path]:
    """Return the sorted leftover paths under root."""
    found = [root / TARGET_DIR_NAME] if include_target and (root / TARGET_DIR_NAME).is_dir() else []
    for directory, subdirs, files in os.walk(root):
        here = Path(directory)
        found += [here / name for name in subdirs if name in CACHE_DIR_NAMES]
        found += [here / name for name in files if fnmatch.fnmatch(name, PROFILE_FILE_PATTERN)]
        subdirs[:] = [name for name in subdirs if name not in NEVER_WALKED_DIR_NAMES]
    return sorted(found)


def size_of(path: Path) -> int:
    """Bytes under path; symlinks are not followed."""
    if path.is_dir() and not path.is_symlink():
        return sum(item.lstat().st_size for item in path.rglob("*") if not item.is_dir())
    return path.lstat().st_size


def remove(path: Path) -> None:
    """Delete a leftover. A symlink is unlinked, so what it points to survives."""
    if path.is_dir() and not path.is_symlink():
        shutil.rmtree(path)
    else:
        path.unlink()


def human_size(size: float) -> str:
    """Format a byte count with the largest unit that keeps it under 1024."""
    for unit in UNITS[:-1]:
        if size < 1024:
            return f"{size:.1f} {unit}"
        size /= 1024
    return f"{size:.1f} {UNITS[-1]}"


def main(argv: list[str] | None = None, root: Path = PROJECT_ROOT) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--apply", action="store_true", help="delete the leftovers instead of listing them")
    parser.add_argument("--target", action="store_true", help="also remove cargo's target/ directory")
    args = parser.parse_args(argv)

    leftovers = find_leftovers(root, include_target=args.target)
    sizes = {path: size_of(path) for path in leftovers}
    for path, size in sizes.items():
        print(f"{human_size(size):>10}  {path.relative_to(root)}")
    total = human_size(sum(sizes.values()))

    if not args.apply:
        print(f"Dry run: {len(leftovers)} paths, {total}. Pass --apply to delete them.")
        return 0
    for path in leftovers:
        remove(path)
    print(f"Deleted {len(leftovers)} paths, {total}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
