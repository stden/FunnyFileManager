"""Create the Windows shortcut and batch file with Python orchestration."""

import base64
import ctypes
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

DESCRIPTION = "Funny File Manager - Terminal-based file manager inspired by Far Manager"
PROFILE_ID = "{ae00283a-2dbb-5ffe-a759-4deb9a3046e0}"


def desktop_directory():
    buffer = ctypes.create_unicode_buffer(32768)
    result = ctypes.windll.shell32.SHGetFolderPathW(None, 0x10, None, 0, buffer)
    if result:
        raise OSError(f"Cannot find the Windows desktop: HRESULT {result:#x}")
    return Path(buffer.value)


def install_profile(executable):
    """Run the noninteractive profile installer. Older FFM builds reject the flag."""
    try:
        subprocess.run(
            [str(executable), "--install-terminal-profile"], check=True, timeout=10,
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
    except (OSError, subprocess.SubprocessError) as error:
        print(f"Using the default Windows Terminal profile. FFM profile setup failed: {error}", file=sys.stderr)
        return False
    return True


def properties(root, executable, terminal, profile=False):
    selection = f'-p "{PROFILE_ID}" ' if profile else ""
    return {"target": "wt.exe" if terminal else str(executable),
            "arguments": f'{selection}-d "{root}" -- "{executable}"' if terminal else "",
            "working_directory": "" if terminal else str(root),
            "icon": str(executable) + ",0", "description": DESCRIPTION}


def write_shortcut(path, values):
    environment = os.environ.copy()
    environment["FFM_SHORTCUT"] = json.dumps({"path": str(path), **values})
    code = ("$ErrorActionPreference='Stop'; $p=$env:FFM_SHORTCUT|ConvertFrom-Json; "
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($p.path); "
            "$s.TargetPath=$p.target; $s.Arguments=$p.arguments; $s.WorkingDirectory=$p.working_directory; "
            "$s.IconLocation=$p.icon; $s.Description=$p.description; $s.Save()")
    host = shutil.which("pwsh.exe") or shutil.which("powershell.exe")
    if not host:
        raise OSError("A PowerShell host is required for the WScript shortcut adapter.")
    encoded = base64.b64encode(code.encode("utf-16-le")).decode("ascii")
    subprocess.run([host, "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded],
                   env=environment, check=True)


def main(root):
    executable = root / "target/release/ffm.exe"
    try:
        if not executable.is_file():
            print(f"FFM executable not found at {executable}")
            print("Building FFM in release mode...")
            subprocess.run(["cargo", "build", "--release"], cwd=root, check=False)
            if not executable.is_file():
                print("Failed to build FFM. Please run 'cargo build --release' manually.", file=sys.stderr)
                return 1
        desktop = desktop_directory()
        shortcut = desktop / "FunnyFileManager.lnk"
        terminal = bool(shutil.which("wt.exe"))
        values = properties(root, executable, terminal, terminal and install_profile(executable))
        write_shortcut(shortcut, values)
        batch = desktop / "FunnyFileManager.bat"
        command = f'"{values["target"]}" {values["arguments"]}'.rstrip()
        batch.write_text(f'@echo off\ncd /d "{root}"\nstart "" {command}\n', encoding="utf-8")
        print(f"Desktop shortcut created successfully at: {shortcut}")
        print(f"Batch file created at: {batch}")
        return 0
    except (OSError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        return 1
