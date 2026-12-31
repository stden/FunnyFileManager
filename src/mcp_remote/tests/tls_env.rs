//! Environment overrides for MCP certificate verification.

use super::TlsEnvOverride;

#[test]
fn tls_override_normalizes_known_values_and_inherits_on_unknown_input() {
    for (expected, inputs) in [
        (TlsEnvOverride::AllowInsecure, ["0", " FALSE ", "No", "off"]),
        (TlsEnvOverride::EnforceVerify, ["1", " True ", "YES", "on"]),
        (TlsEnvOverride::Inherit, ["", "  ", "disabled", "2"]),
    ] {
        for raw in inputs {
            assert_eq!(TlsEnvOverride::from_env_value(raw), expected, "{raw}");
        }
    }
}
