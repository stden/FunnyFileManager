<!-- Purpose: Specifies expected Windows runtime behavior and diagnostics. -->

# 🪟 Windows Runtime Behavior Specification

## 📖 Purpose

Define the Windows-specific runtime behavior that `ffm` must preserve for command execution, system report collection, and drive discovery.

## 🎯 Scope

- Command-line shell execution triggered from `:` command mode ([spawn.rs](../../src/ops/shell/spawn.rs)) and interactive console launches ([console.rs](../../src/ops/shell/console.rs))
- Windows diagnostic viewers opened by built-in commands such as `winmsg` and `winperf` ([windows.rs](../../src/windows.rs), [report.rs](../../src/windows/report.rs))
- Local drive discovery for drive-picker overlays and startup panel state ([drive_entry.rs](../../src/models/drive_entry.rs), [windows.rs](../../src/platform/windows.rs))
- Elevated Chocolatey upgrades ([packages.rs](../../src/ops/packages.rs), [elevated_upgrade.py](../../src/ops/packages/elevated_upgrade.py)), Print Spooler ([spooler.rs](../../src/ops/dispatch/spooler.rs)), process-tree job cleanup ([process_tree.rs](../../src/windows/process_tree.rs)), network drives ([network_drives.rs](../../src/ops/network_drives.rs)), disk/temp/volume maintenance ([disk_cleanup.rs](../../src/ops/disk_cleanup.rs), [system_temp_cleanup.rs](../../src/ops/system_temp_cleanup.rs), [volume_maintenance.rs](../../src/ops/volume_maintenance.rs)), and WSL management ([wsl.rs](../../src/wsl.rs))

## 📐 Requirements

### 💻 Shell Execution

- On Windows, `:` shell-backed commands must be launched through `cmd` ([spawn.rs](../../src/ops/shell/spawn.rs)).
- The command invocation must include `/D` before `/C` so `cmd` ignores AutoRun registry hooks.
- Shell commands must inherit the active panel path as their working directory.
- Piped `:` shell commands must pass `CREATE_NO_WINDOW` and run without opening an extra console window, attached to a kill-on-close job object ([process_tree.rs](../../src/windows/process_tree.rs)) for bounded cancellation.
- Interactive console commands (such as `Shift+Enter` or Windows CLI tools launched directly via [console.rs](../../src/ops/shell/console.rs)) intentionally open a visible console window.

### 🪟 Python Reports

- Windows report collectors ([system_messages.py](../../src/windows/system_messages.py), [performance.py](../../src/windows/performance.py)) must remain compatible with Python 3.9+ syntax (checked by [test_python_version.py](../../scripts/tests/test_python_version.py)) and invoke `"python.exe"` on `PATH` from [report.rs](../../src/windows/report.rs) without requiring an extra runtime version probe.
- Report commands pass `-I` to isolate imports from the current directory and Python environment settings.
- Report commands pass `-X utf8` for text that the Rust viewer can decode.
- Embedded Python collectors use native Windows APIs (`wevtapi`, `kernel32`) and perform read-only operations.
- Report commands pass `CREATE_NO_WINDOW`, running hidden without a separate console window.

### ⬆️ Chocolatey Package Elevation

- Elevated Chocolatey upgrades ([packages.rs](../../src/ops/packages.rs)) run `TerminalSuspension` in the foreground, invoking `python.exe -I -X utf8 -c` with [elevated_upgrade.py](../../src/ops/packages/elevated_upgrade.py) (omitting `CREATE_NO_WINDOW`).
- [elevated_upgrade.py](../../src/ops/packages/elevated_upgrade.py) validates the fixed `["upgrade", "all", "-y"]` arguments, launches `choco.exe` via Win32 `ShellExecuteExW` (`"runas"`, `nShow = 1`), waits via `WaitForSingleObject`, and returns the installer exit code.

### 🛣️ Drive Discovery & Windows Services

- Windows drive enumeration ([drive_entry.rs](../../src/models/drive_entry.rs), [windows.rs](../../src/platform/windows.rs)) must use the Win32 `GetLogicalDrives` bitmask rather than probing `A:\` through `Z:\` with filesystem existence checks.
- Each set bit from 0 through 25 must map to drive letters `A:` through `Z:` respectively.
- Returned drive paths must use the canonical `X:\` form.
- Returned drive paths must be ordered by ascending drive letter.
- Windows runtime commands also cover Print Spooler (`StartSpooler` in [spooler.rs](../../src/ops/dispatch/spooler.rs)), SMB network drive mounting ([network_drives.rs](../../src/ops/network_drives.rs)), disk/temp/volume maintenance ([disk_cleanup.rs](../../src/ops/disk_cleanup.rs), [system_temp_cleanup.rs](../../src/ops/system_temp_cleanup.rs), [volume_maintenance.rs](../../src/ops/volume_maintenance.rs)), and WSL distribution operations ([wsl.rs](../../src/wsl.rs); user-facing detail in [windows-behavior.md](../knowledge-base/08-platform-support/windows-behavior.md)).

### 🌍 Cross-Platform Boundaries

- Non-Windows targets must continue using the existing POSIX shell path for shell-backed commands.
- Non-Windows targets must not attempt to execute Windows-only report collectors.
- Non-Windows targets must continue returning `/` as the root drive entry.

## 🚫 Non-Goals

- Defining Windows installer behavior
- Defining registry changes outside the child process invocation requirements above
- Defining report content beyond the invocation contract
