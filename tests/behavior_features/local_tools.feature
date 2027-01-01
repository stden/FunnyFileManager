# Purpose: Exercise tool commands through the real keyboard and screen.
Feature: Local tools preserve control over side effects
  Background:
    Given an isolated acceptance workspace

  Scenario: Cancel a torrent before opening any files or contacting peers
    When I type characters ":torrent add missing.torrent"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Download torrent"
    When I dispatch the keys "Esc"
    Then the rendered screen excludes "Download torrent"
    And the tool dialog is closed

  Scenario: An isolated inventory shows client names without requiring installed clients
    When I type characters ":llms"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Local model files and manifests: 0"
    And the rendered screen contains "Claude Code"
    And the rendered screen contains "Antigravity"
    When I dispatch the keys "Esc"
    Then the tool dialog is closed

  Scenario: Diagnostics opens a report and returns to the panels
    When I type characters ":debug"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Recent events"
    When I dispatch the keys "Esc"
    Then the tool dialog is closed

  Scenario Outline: The default answer leaves the local profile intact
    Given isolated local CLI profiles
    When I type characters ":chats"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Local AI sessions"
    When I type characters "<key>"
    Then the profile reset asks for "<client>" with No selected
    When I dispatch the keys "Enter"
    Then all isolated profiles are unchanged

    Examples:
      | key | client      |
      | 1   | Codex       |
      | 2   | Gemini CLI  |
      | 3   | Claude Code |
