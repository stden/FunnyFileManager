//! Purpose: The checked-in client config grants no opt-in authority.

#[test]
fn the_repository_mcp_config_enables_no_privileged_tools() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../../.mcp.json")).unwrap();
    for (name, server) in config["mcpServers"].as_object().unwrap() {
        for flag in ["FFM_MCP_ALLOW_APPLICATION", "FFM_MCP_ALLOW_KDBX"] {
            let value = server["env"][flag].as_str().unwrap_or("0");
            assert_ne!(value, "1", "{name} enables {flag} for every agent");
        }
    }
}
