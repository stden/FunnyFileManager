//! Purpose: Report an already tuned Windows host without probing Balanced-only settings.

use super::*;

fn tuned_host(program: &str, args: &[&str]) -> Output {
    match program {
        "powercfg.exe" => output(0, HIGH_PERF_GUID, ""),
        "reg.exe" if args.contains(&"GlobalUserDisabled") => {
            output(0, "GlobalUserDisabled REG_DWORD 0x1", "")
        }
        "reg.exe" if args.contains(&"StartupDelayInMSec") => {
            output(0, "StartupDelayInMSec REG_DWORD 0x0", "")
        }
        _ => output(1, "", ""),
    }
}

#[test]
fn applied_tweaks_are_recognized_and_skip_the_balanced_throttle_query() {
    let calls = RefCell::new(Vec::new());
    let findings = probe_all(&|program, args| {
        calls.borrow_mut().push(args.join(" "));
        Ok(tuned_host(program, args))
    });
    let detail = |id| {
        let finding = findings.iter().find(|finding| finding.id == id);
        finding.expect("finding").detail.as_str()
    };
    assert_eq!(
        detail(BottleneckId::PowerThrottling),
        "High/Ultimate Performance plan active"
    );
    assert!(!detail(BottleneckId::MemoryPressure).contains("background apps enabled"));
    assert_eq!(
        detail(BottleneckId::StartupBloat),
        "0 startup Run entries; delay disabled"
    );
    let throttle_queried = calls
        .borrow()
        .iter()
        .any(|call| call.contains("PROCTHROTTLEMAX"));
    assert!(!throttle_queried);
}
