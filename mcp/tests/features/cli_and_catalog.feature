# Purpose: Verify MCP CLI flags, JSON logging, tool-catalog filters, and read-only mode.
Feature: MCP server CLI flags and catalog filtering
  As an MCP client or administrator
  I want predictable CLI flags, JSON logging, tool filtering, and read-only guards
  So that deployments expose only intended capabilities

  Scenario: Help and version flags exit cleanly and unknown or invalid flags fail
    When I run ffm-mcp with arguments "--help"
    Then CLI exit status should be 0
    And CLI stdout should contain "USAGE:"
    When I run ffm-mcp with arguments "--version"
    Then CLI exit status should be 0
    And CLI stdout should contain "ffm-mcp"
    When I run ffm-mcp with arguments "--no-such-flag"
    Then CLI exit status should be non-zero
    And CLI stderr should contain "unknown argument"
    When I run ffm-mcp with arguments "--max-body-bytes 10"
    Then CLI exit status should be non-zero

  Scenario: Tool group filtering, disabled tools, and JSON logging over stdio
    Given a temporary directory
    And server CLI arguments "--tools core --disable-tools delete --request-timeout-secs 5 --log-json"
    When I start an EOF stdio session listing tools and logs
    Then the server should exit cleanly after its input closes
    And the exposed tool list should contain "view_file"
    And the exposed tool list should not contain "delete"
    And the exposed tool list should not contain "s3_list_profiles"
    And stderr should contain valid JSON log lines

  Scenario: Read-only mode blocks writes while disabled tools fail cleanly
    Given a temporary directory
    And a file "readonly.txt" with content "keep me"
    And server environment variable "FFM_MCP_READONLY" is "1"
    And server CLI arguments "--disable-tools permissions"
    When I try to create file "blocked.txt" with content "nope"
    Then the operation should fail with "read-only"
    And the server should exit cleanly after its input closes
    When I clear the readonly flag on "readonly.txt"
    Then the operation should fail
    When I view file "readonly.txt"
    Then the result should contain "keep me"
