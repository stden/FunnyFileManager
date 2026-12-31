//! Purpose: Unit tests for Registry/Store parsers, deduplication, and backend runners.

use std::cell::RefCell;
use std::io;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::process::{ExitStatus, Output};

use super::backend::{install_with, scan_with};
use super::parse::{build_inventory, parse_uninstall_registry};
use super::parse_appx::parse_appx_packages;
use crate::models::win_foss::{AppSource, AppStatus, WingetPackageId};

pub(super) fn output(code: u32, stdout: &str, stderr: &str) -> Output {
    #[cfg(unix)]
    let code = i32::try_from(code).unwrap() << 8;
    Output {
        status: ExitStatus::from_raw(code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }
}

#[test]
fn registry_parser_filters_system_components_parents_updates_and_blanks() {
    let raw = "\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Edge
    DisplayName    REG_SZ    Microsoft Edge
    DisplayVersion    REG_SZ    159.0
    Publisher    REG_SZ    Microsoft Corporation
    InstallDate    REG_SZ    20260101
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SysComp
    DisplayName    REG_SZ    Hidden Component
    SystemComponent    REG_DWORD    0x1
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SubUpdate
    DisplayName    REG_SZ    KB5001
    ParentKeyName    REG_SZ    MainApp
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hotfix
    DisplayName    REG_SZ    Patch 1
    ReleaseType    REG_SZ    Security Update
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\NoName
    DisplayVersion    REG_EXPAND_SZ    1.0
";
    let parsed = parse_uninstall_registry(raw);
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].name.as_str(), "Microsoft Edge");
    assert_eq!(parsed[0].version.as_deref(), Some("159.0"));
    assert_eq!(
        parsed[0].publisher.as_deref(),
        Some("Microsoft Corporation")
    );
    assert_eq!(parsed[0].source, AppSource::Registry);
}

#[test]
fn appx_parser_maps_friendly_names_and_drops_runtime_noise() {
    let raw = "\
HKEY_CURRENT_USER\\Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages
HKEY_CURRENT_USER\\...\\Packages\\5319275A.WhatsAppDesktop_2.2648.101.0_x64__cv1g1gvanyjgm
HKEY_CURRENT_USER\\...\\Packages\\Microsoft.VCLibs.140.00_14.0.33519.0_x64__8wekyb3d8bbwe
HKEY_CURRENT_USER\\...\\Packages\\Microsoft.NET.Native.Runtime.2.2_2.2.28604.0_x64__8wekyb3d8bbwe
HKEY_CURRENT_USER\\...\\Packages\\OpenAI.Codex_26.1215.5372.0_x64__2p2nqsd0c76g0
HKEY_CURRENT_USER\\...\\Packages\\Vendor.CustomTool_1.2.3456.0_x64__abc
";
    let parsed = parse_appx_packages(raw);
    let names: Vec<(&str, Option<&str>)> = parsed
        .iter()
        .map(|app| (app.name.as_str(), app.version.as_deref()))
        .collect();
    assert_eq!(
        names,
        vec![
            ("WhatsApp", Some("2.2648.101.0")),
            ("OpenAI Codex Desktop", Some("26.1215.5372.0")),
            ("CustomTool", Some("1.2.3456.0")),
        ]
    );
}

#[test]
fn build_inventory_deduplicates_preferring_registry_and_merging_metadata() {
    let mut raw = parse_appx_packages(
        "HKEY_CURRENT_USER\\...\\Packages\\5319275A.WhatsAppDesktop_2.2648.0_x64__x\n",
    );
    raw.extend(parse_uninstall_registry(
        "HKEY_CURRENT_USER\\Uninstall\\WhatsApp\n    DisplayName    REG_SZ    WhatsApp\n    Publisher    REG_SZ    Meta\n",
    ));
    let apps = build_inventory(raw);
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].source, AppSource::Registry);
    assert_eq!(apps[0].version.as_deref(), Some("2.2648.0"));
    assert_eq!(apps[0].publisher.as_deref(), Some("Meta"));
    assert!(matches!(apps[0].status, AppStatus::Replaceable(_)));
}

#[test]
fn scan_with_queries_uninstall_and_appx_hives() {
    let calls = RefCell::new(Vec::new());
    let apps = scan_with(&|prog, args| {
        calls
            .borrow_mut()
            .push(format!("{prog} {}", args.join(" ")));
        if args.contains(&"/s") {
            return Ok(output(
                0,
                "HKEY_LOCAL_MACHINE\\Uninstall\\Git\n    DisplayName    REG_SZ    Git\n",
                "",
            ));
        }
        Ok(output(
            0,
            "HKEY_CURRENT_USER\\...\\Packages\\Microsoft.OutlookForWindows_1.0_x64__x\n",
            "",
        ))
    });
    assert_eq!(calls.borrow().len(), 4);
    assert_eq!(apps.len(), 2);
}

#[test]
fn install_with_runs_winget_and_propagates_errors() {
    let calls = RefCell::new(Vec::new());
    let ok = install_with(WingetPackageId::new("Mozilla.Firefox"), &|prog, args| {
        calls
            .borrow_mut()
            .push(format!("{prog} {}", args.join(" ")));
        Ok(output(0, "", ""))
    });
    assert!(ok.is_ok());
    assert!(calls.borrow()[0].contains("winget.exe install --id Mozilla.Firefox -e"));

    let err = install_with(WingetPackageId::new("Mozilla.Firefox"), &|_, _| {
        Ok(output(1, "", "network error"))
    })
    .unwrap_err();
    assert!(err.to_string().contains("network error"));

    let io_err = install_with(WingetPackageId::new("Mozilla.Firefox"), &|_, _| {
        Err(io::ErrorKind::NotFound.into())
    })
    .unwrap_err();
    assert_eq!(io_err.kind(), io::ErrorKind::NotFound);
}

#[cfg(windows)]
#[test]
fn windows_winget_lookup_handles_missing_and_present_plans() {
    use crate::packages::{Elevation, Manager, UpdatePlan};
    use std::path::PathBuf;

    assert!(super::backend::find_winget(&[]).is_err());
    let plan = UpdatePlan {
        manager: Manager::Winget,
        executable: PathBuf::from(r"C:\bin\winget.exe"),
        elevation: Elevation::CurrentUser,
    };
    assert_eq!(
        super::backend::find_winget(&[plan]).unwrap(),
        PathBuf::from(r"C:\bin\winget.exe")
    );
}
