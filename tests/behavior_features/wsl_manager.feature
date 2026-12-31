# Purpose: Verify WSL Distributions Manager modal, background updates, opening root, and error feedback.
Feature: WSL distributions manager
  As a FunnyFileManager user working with WSL distributions
  I want to inspect distributions, run updates, and open a distribution root in a panel
  So that WSL workflows stay responsive inside the dual-panel UI

  Scenario: Open WSL manager, update WSL and Debian packages, and open distribution root
    Given an isolated acceptance workspace
    And a fixture WSL backend with mode healthy
    When I dispatch "Ctrl+Alt+W" against the WSL fixture waiting for "Debian"
    Then the rendered screen contains "Ubuntu"
    And the rendered screen contains "Enter Open root"
    When I dispatch "Down F5" against the WSL fixture waiting for "WSL platform updated"
    Then the rendered screen contains "WSL platform updated"
    When I dispatch "F6" against the WSL fixture waiting for "Packages updated in Debian"
    Then the rendered screen contains "Packages updated in Debian"
    When I dispatch "Enter" against the WSL fixture waiting for "wsl-hello"
    Then the rendered screen contains "wsl-hello"
    And the fixture WSL backend recorded "refresh, update, packages:Debian, open:Debian"
    When I dispatch the keys "Esc"
    Then the overlay is closed

  Scenario: WSL update failures surface cleanly inside the WSL manager dialog
    Given an isolated acceptance workspace
    And a fixture WSL backend with mode failing
    When I dispatch "Ctrl+Alt+W" against the WSL fixture waiting for "Debian"
    When I dispatch "F5" against the WSL fixture waiting for "WSL platform update failed"
    Then the rendered screen contains "WSL platform update failed"
    When I dispatch the keys "Esc"
    Then the overlay is closed
