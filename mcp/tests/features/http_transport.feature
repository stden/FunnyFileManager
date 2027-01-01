# Purpose: Verify MCP Streamable HTTP health, CORS, auth, rate limiting, size caps, and tool calls.
Feature: MCP Streamable HTTP transport
  As an MCP remote client
  I want HTTP health checks, CORS preflight, Bearer authentication, rate limiting, and tool execution
  So that remote MCP access is both secure and observable

  Scenario: Health check, CORS preflight, 404 routing, Bearer auth, and rate limiting
    Given a temporary directory
    And a file "token.txt" with content "bdd-secret-token"
    When I start the HTTP server with options "--token-file ${ROOT}/token.txt --allow-host localhost --allow-origin https://app.example --max-body-bytes 1024 --auth-rate-limit 2 --stateless --log-json"
    When I send HTTP GET to "/health"
    Then the HTTP status should be 200
    And the HTTP body should contain "ffm-mcp"
    And the HTTP body should contain "tool_calls_total"
    When I send HTTP GET to "/does-not-exist"
    Then the HTTP status should be 404
    When I send HTTP OPTIONS to "/mcp" with header "Origin" = "https://app.example" and body ""
    Then the HTTP status should be 204
    When I send HTTP OPTIONS to "/mcp" with header "Origin" = "https://evil.example" and body ""
    Then the HTTP status should be 403
    When I send HTTP POST to "/mcp" with header "Content-Type" = "application/json" and body "{}"
    Then the HTTP status should be 401
    When I send HTTP POST to "/mcp" with header "Authorization" = "Bearer wrong" and body "{}"
    Then the HTTP status should be 401
    When I send HTTP POST to "/mcp" with header "Authorization" = "Bearer wrong" and body "{}"
    Then the HTTP status should be 429
    When I stop the HTTP server

  Scenario: Origin check, max-body-bytes rejection, and authenticated view_file over HTTP
    Given a temporary directory
    And a file "hello.txt" with content "hello via http"
    When I start the HTTP server with options "--token http-secret --allow-origin https://allowed.test --max-body-bytes 1024 --stateless"
    When I call HTTP MCP view_file for "hello.txt" on "/mcp" with token "http-secret" and origin "https://evil.test"
    Then the HTTP status should be 403
    When I send HTTP POST to "/mcp" with body of 1500 bytes and Bearer token "http-secret"
    Then the HTTP status should be 413
    When I call HTTP MCP view_file for "hello.txt" on "/mcp" with token "http-secret" and origin "https://allowed.test"
    Then the HTTP status should be 200
    And the HTTP body should contain "hello via http"
    When I stop the HTTP server
