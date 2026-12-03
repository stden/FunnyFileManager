//! Purpose: Exercise error handling in the MCP installer test fixture.

use super::{io, ClientId, FakeMachine, Scope};

#[test]
fn writing_a_config_at_an_unsupported_scope_returns_an_error() {
    let machine = FakeMachine::new().expect("create fake machine");
    let error = machine
        .write_config(ClientId::ClaudeDesktop, Scope::CurrentFolder, "{}")
        .expect_err("Claude Desktop has no per-folder configuration");
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}
