//! Purpose: Pure parsers and registry specs for Windows Performance & Power tweaks.

use crate::models::win_opt::{OptimizationId, OptimizationStatus};

pub(super) const HIGH_PERFORMANCE_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub(super) const ULTIMATE_PERFORMANCE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
pub(super) const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

/// Registry specification for applying or reverting an optimization via `reg.exe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RegSpec {
    pub key: &'static str,
    pub value: &'static str,
    pub kind: &'static str,
    pub optimized: &'static str,
    pub default: &'static str,
}

const GAME_MODE_SPEC: RegSpec = RegSpec {
    key: r"HKCU\Software\Microsoft\GameBar",
    value: "AutoGameModeEnabled",
    kind: "REG_DWORD",
    optimized: "1",
    default: "0",
};
const WINDOW_ANIM_SPEC: RegSpec = RegSpec {
    key: r"HKCU\Control Panel\Desktop\WindowMetrics",
    value: "MinAnimate",
    kind: "REG_SZ",
    optimized: "0",
    default: "1",
};
const VISUAL_FX_SPEC: RegSpec = RegSpec {
    key: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
    value: "VisualFXSetting",
    kind: "REG_DWORD",
    optimized: "2",
    default: "0",
};
const TRANSPARENCY_SPEC: RegSpec = RegSpec {
    key: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
    value: "EnableTransparency",
    kind: "REG_DWORD",
    optimized: "0",
    default: "1",
};
const MENU_DELAY_SPEC: RegSpec = RegSpec {
    key: r"HKCU\Control Panel\Desktop",
    value: "MenuShowDelay",
    kind: "REG_SZ",
    optimized: "50",
    default: "400",
};
const HAGS_SPEC: RegSpec = RegSpec {
    key: r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
    value: "HwSchMode",
    kind: "REG_DWORD",
    optimized: "2",
    default: "1",
};

/// Returns the registry specification for a registry-backed optimization, or `None` for `PowerPlan`.
#[must_use]
pub(super) const fn reg_spec(id: OptimizationId) -> Option<RegSpec> {
    match id {
        OptimizationId::PowerPlan => None,
        OptimizationId::GameMode => Some(GAME_MODE_SPEC),
        OptimizationId::WindowAnimations => Some(WINDOW_ANIM_SPEC),
        OptimizationId::VisualEffects => Some(VISUAL_FX_SPEC),
        OptimizationId::TransparencyEffects => Some(TRANSPARENCY_SPEC),
        OptimizationId::MenuShowDelay => Some(MENU_DELAY_SPEC),
        OptimizationId::HardwareGpuScheduling => Some(HAGS_SPEC),
    }
}

/// Evaluates `powercfg /getactivescheme` stdout into an optimization status.
#[must_use]
pub(super) fn parse_active_power_scheme(output: &str) -> OptimizationStatus {
    let Some(guid) = find_guid(output) else {
        return OptimizationStatus::Unknown;
    };
    if guid.eq_ignore_ascii_case(HIGH_PERFORMANCE_GUID)
        || guid.eq_ignore_ascii_case(ULTIMATE_PERFORMANCE_GUID)
    {
        OptimizationStatus::Optimized
    } else {
        OptimizationStatus::Default
    }
}

/// Evaluates `reg query` output (`None` when the key/value does not exist).
#[must_use]
pub(super) fn evaluate_reg_status(id: OptimizationId, output: Option<&str>) -> OptimizationStatus {
    let Some(text) = output else {
        return OptimizationStatus::Default;
    };
    match id {
        OptimizationId::PowerPlan => parse_active_power_scheme(text),
        OptimizationId::GameMode => dword_status(text, "AutoGameModeEnabled", 1),
        OptimizationId::WindowAnimations => sz_status(text, "MinAnimate", "0"),
        OptimizationId::VisualEffects => dword_status(text, "VisualFXSetting", 2),
        OptimizationId::TransparencyEffects => dword_status(text, "EnableTransparency", 0),
        OptimizationId::MenuShowDelay => menu_delay_status(text),
        OptimizationId::HardwareGpuScheduling => dword_status(text, "HwSchMode", 2),
    }
}

fn dword_status(output: &str, name: &str, target: u32) -> OptimizationStatus {
    match parse_reg_dword(output, name) {
        Some(value) if value == target => OptimizationStatus::Optimized,
        _ => OptimizationStatus::Default,
    }
}

fn sz_status(output: &str, name: &str, target: &str) -> OptimizationStatus {
    match parse_reg_sz(output, name) {
        Some(value) if value == target => OptimizationStatus::Optimized,
        _ => OptimizationStatus::Default,
    }
}

fn menu_delay_status(output: &str) -> OptimizationStatus {
    let optimized = parse_reg_sz(output, "MenuShowDelay")
        .and_then(|value| value.parse::<u32>().ok())
        .is_some_and(|ms| ms <= 100);
    if optimized {
        OptimizationStatus::Optimized
    } else {
        OptimizationStatus::Default
    }
}

/// Extracts a `REG_DWORD` value from `reg.exe query` output.
#[must_use]
pub(super) fn parse_reg_dword(output: &str, value_name: &str) -> Option<u32> {
    let raw = parse_reg_value(output, value_name, "REG_DWORD")?;
    if let Some(hex) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).ok()
    } else {
        raw.parse::<u32>().ok()
    }
}

/// Extracts a `REG_SZ` value from `reg.exe query` output.
#[must_use]
pub(super) fn parse_reg_sz<'a>(output: &'a str, value_name: &str) -> Option<&'a str> {
    parse_reg_value(output, value_name, "REG_SZ")
}

fn parse_reg_value<'a>(output: &'a str, value_name: &str, expected_type: &str) -> Option<&'a str> {
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() != Some(value_name) || parts.next() != Some(expected_type) {
            continue;
        }
        if let Some((_, rest)) = line.split_once(expected_type) {
            return Some(rest.trim());
        }
    }
    None
}

fn find_guid(output: &str) -> Option<&str> {
    output
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '{' | '}' | '(' | ')'))
        .find(|token| is_guid(token))
}

fn is_guid(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(idx, &byte)| match idx {
        8 | 13 | 18 | 23 => byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}
