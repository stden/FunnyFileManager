//! Purpose: Registry configuration and parsing agree on Windows optimization values.

use super::super::parse::reg_spec;
use super::{evaluate_reg_status, OptimizationId, OptimizationStatus};

#[test]
fn registry_specs_agree_with_the_status_parser() {
    assert!(reg_spec(OptimizationId::PowerPlan).is_none());
    for (id, value) in [
        (OptimizationId::GameMode, "AutoGameModeEnabled"),
        (OptimizationId::WindowAnimations, "MinAnimate"),
        (OptimizationId::VisualEffects, "VisualFXSetting"),
        (OptimizationId::TransparencyEffects, "EnableTransparency"),
        (OptimizationId::MenuShowDelay, "MenuShowDelay"),
        (OptimizationId::HardwareGpuScheduling, "HwSchMode"),
    ] {
        let spec = reg_spec(id).expect("registry-backed optimization");
        assert_eq!(spec.value, value);
        for (setting, expected) in [
            (spec.optimized, OptimizationStatus::Optimized),
            (spec.default, OptimizationStatus::Default),
        ] {
            let output = format!(
                "{}\r\n    {value}    {}    {setting}\r\n",
                spec.key, spec.kind
            );
            assert_eq!(evaluate_reg_status(id, Some(&output)), expected);
        }
    }
}

#[test]
fn absent_registry_values_are_distinct_from_decimal_and_hex_values() {
    use super::super::parse::{parse_reg_dword, BALANCED_GUID};

    assert_eq!(
        parse_reg_dword("Unrelated REG_DWORD 0x1", "MinAnimate"),
        None
    );
    assert_eq!(parse_reg_dword("Value REG_DWORD 0X2", "Value"), Some(2));
    let output = format!("Power Scheme GUID: {{{BALANCED_GUID}}}");
    assert_eq!(
        evaluate_reg_status(OptimizationId::PowerPlan, Some(&output)),
        OptimizationStatus::Default,
    );
}
