//! Purpose: Raw Registry, `AppX` Store, and `winget` process fixtures for `win_foss` BDD.

use std::io;
use std::process::{ExitStatus, Output};

use crate::models::win_foss::WingetPackageId;
use crate::ops::win_foss::bdd_scan_with as scan_with;

#[derive(Default)]
pub(in crate::application::tests::bdd) struct Fixture;

const HKLM_UNINSTALL: &str = concat!(
    r"
HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Claude
    DisplayName    REG_SZ    Claude Desktop
    DisplayVersion    REG_SZ    0.7.0
    Publisher    REG_SZ    Anthropic

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Edge
    DisplayName    REG_SZ    Microsoft Edge
    DisplayVersion    REG_SZ    130.0

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Edge
    DisplayName    REG_SZ    Microsoft Edge
    Publisher    REG_SZ    Microsoft

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Office
    DisplayName    REG_SZ    Microsoft Office
    DisplayVersion    REG_SZ    16.0
    Publisher    REG_SZ    Microsoft

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Teams
    DisplayName    REG_SZ    Microsoft Teams
    DisplayVersion    REG_SZ    2.0
    Publisher    REG_SZ    Microsoft

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Photoshop
    DisplayName    REG_SZ    Adobe Photoshop
    DisplayVersion    REG_SZ    2025

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\TeamViewer
    DisplayName    REG_SZ    TeamViewer
    DisplayVersion    REG_SZ    15.0

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRAR
    DisplayName    REG_SZ    WinRAR
    DisplayVersion    REG_SZ    7.0

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\SysOnly
    DisplayName    REG_SZ    Hidden Component
    SystemComponent    REG_DWORD    0x1

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\SubPatch
    DisplayName    REG_SZ    Sub Patch
    ParentKeyName    REG_SZ    MainApp

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Hotfix
    DisplayName    REG_SZ    KB5001234
    ReleaseType    REG_SZ    Security Update

HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\BlankName
    DisplayName    REG_SZ",
    "       \n"
);

const WOW_UNINSTALL: &str = r"
HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Git
    DisplayName    REG_SZ    Git 2.47
    DisplayVersion    REG_SZ    2.47.1
    Publisher    REG_SZ    Git

HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Audio
    DisplayName    REG_SZ    Custom Audio Driver

HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\CaseA
    DisplayName    REG_SZ    alphaApp

HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\CaseB
    DisplayName    REG_SZ    AlphaApp
";

const APPX_OUTPUT: &str = r"
HKEY_CURRENT_USER\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages\Microsoft.NET.Native_1.0_x64__8wekyb3d8bbwe
HKEY_CURRENT_USER\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages\Microsoft.Whiteboard_24.0.1_x64__8wekyb3d8bbwe
HKEY_CURRENT_USER\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages\Contoso.MyTool_1.0_x64__xyz
HKEY_CURRENT_USER\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages\PlainStoreApp_2.1_x64__abc
HKEY_CURRENT_USER\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages\NoUnderscoreEntry
";

pub(super) fn scan_fixture_inventory() -> Vec<crate::models::win_foss::InstalledApp> {
    scan_with(&run_reg_fixture)
}

fn run_reg_fixture(_program: &str, args: &[&str]) -> io::Result<Output> {
    let key = args.get(1).copied().unwrap_or("");
    if key.contains("WOW6432Node") {
        Ok(fake_output(0, WOW_UNINSTALL, ""))
    } else if key.contains("HKCU\\SOFTWARE") {
        Ok(fake_output(1, "", "ERROR: missing HKCU"))
    } else if key.contains("AppModel") {
        Ok(fake_output(0, APPX_OUTPUT, ""))
    } else {
        Ok(fake_output(0, HKLM_UNINSTALL, ""))
    }
}

pub(super) fn fake_winget_runner(succeed: bool) -> impl Fn(&str, &[&str]) -> io::Result<Output> {
    move |_prog, _args| {
        if succeed {
            Ok(fake_output(0, "Successfully installed", ""))
        } else {
            Ok(fake_output(1, "", "winget blocked by policy"))
        }
    }
}

pub(super) fn install_outcome_via_tools(outcome: &str, id: WingetPackageId) -> io::Result<()> {
    match outcome {
        "ok" => crate::ops::win_foss::bdd_install_with(id, &fake_winget_runner(true)),
        "error" => Err(io::Error::other(format!("winget blocked for {id}"))),
        other => panic!("unknown win_foss install outcome {other}"),
    }
}

pub(super) fn fake_output(code: i32, stdout: &str, stderr: &str) -> Output {
    Output {
        status: exit_status(code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }
}

fn exit_status(code: i32) -> ExitStatus {
    #[cfg(windows)]
    {
        use std::os::windows::process::ExitStatusExt;
        ExitStatus::from_raw(u32::try_from(code).unwrap_or(1))
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        ExitStatus::from_raw(code << 8)
    }
}
