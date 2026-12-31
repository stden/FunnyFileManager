//! Files reviewed as unsafe boundaries, relative to the repository root.

pub const BOUNDARIES: &[(&str, &str)] = &[
    ("colorer-sys/src/lib.rs", "the Colorer C API and its stubs"),
    (
        "src/diskfree.rs",
        "Windows free-space and drive-type queries",
    ),
    (
        "src/directory/owner.rs",
        "reentrant passwd/group name lookups",
    ),
    (
        "src/highlight/colorer.rs",
        "the safe wrapper over colorer-sys",
    ),
    (
        "src/kdbx/tests_edit.rs",
        "reads a live form's buffer to prove the wipe",
    ),
    (
        "src/kdbx/tests_secrets.rs",
        "reads secret buffers to prove the wipe",
    ),
    ("src/ops/apply/context.rs", "Windows 8.3 short paths"),
    ("src/ops/apply/lists.rs", "Windows code-page conversion"),
    (
        "src/ops/panel_details/windows.rs",
        "Windows hard-link count",
    ),
    (
        "src/ops/shell/console.rs",
        "Windows new-console process creation",
    ),
    (
        "src/ops/shell/console/tests.rs",
        "waits on the console probe's process",
    ),
    (
        "src/platform/windows.rs",
        "Win32 drive mask, file attributes and the environment broadcast",
    ),
    (
        "src/platform/windows/elevation.rs",
        "Win32 token elevation and running a program as administrator",
    ),
    (
        "src/platform/windows/event_log.rs",
        "Win32 wevtapi Event Log queries and XML/message rendering",
    ),
    (
        "src/platform/windows/font.rs",
        "Classic console window DPI, font capture, resizing and restoration",
    ),
    (
        "src/platform/windows/reparse.rs",
        "Win32 FSCTL_GET_REPARSE_POINT check for uninstalled Store Python stubs",
    ),
    (
        "src/platform/windows/network.rs",
        "Win32 NDIS interface counters and unprivileged ICMP echo probes",
    ),
    (
        "src/platform/windows/network_addrs.rs",
        "Win32 GetAdaptersAddresses IPv4, gateway and DNS discovery",
    ),
    (
        "src/platform/windows/pipe.rs",
        "Win32 named pipe to the administrator helper",
    ),
    (
        "src/platform/windows/process_control.rs",
        "Win32 process owner SID lookup, verified terminate and priority",
    ),
    (
        "src/platform/windows/processes.rs",
        "Win32 Toolhelp32 process enumeration and per-process counters",
    ),
    (
        "src/platform/windows/registry/key.rs",
        "Win32 registry key handles and string values",
    ),
    (
        "src/platform/windows/system_info.rs",
        "Win32 system CPU times, memory/pagefile status and uptime",
    ),
    (
        "src/platform/windows/volumes.rs",
        "Win32 mount identity, system directory and OEM report decoding",
    ),
    ("src/recording/tty.rs", "poll(2) on the terminal descriptor"),
    (
        "src/windows/process_tree.rs",
        "job objects that own LSP process trees",
    ),
    ("src/wsl/process/launch.rs", "the Windows directory lookup"),
];
