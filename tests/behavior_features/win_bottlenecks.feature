# Purpose: Verify Windows performance bottleneck scanner navigation, fix confirmation, and rescanning.
Feature: Windows performance bottlenecks dialog
  As a user troubleshooting slow Windows performance
  I want to review detected bottlenecks, toggle items, cancel or confirm fixes, and rescan
  So that diagnostic state updates clearly before and after remediation

  Scenario: Browse bottlenecks, cancel confirmation, confirm injected fixes, and rescan
    Given an isolated acceptance workspace
    And a Windows bottlenecks fixture in admin mode
    Then the rendered screen contains "Windows Performance Bottlenecks"
    And the rendered screen contains "Administrator"
    And the Windows bottlenecks list has 4 checked items
    When I dispatch the keys "Down Space"
    Then the Windows bottlenecks list has 3 checked items
    When I dispatch the keys "a"
    Then the Windows bottlenecks list has 4 checked items
    When I dispatch the keys "f"
    Then the rendered screen contains "Fix Windows Bottlenecks"
    And the Windows bottlenecks confirmation is at No answer
    When I dispatch the keys "Esc"
    Then the rendered screen contains "Windows Performance Bottlenecks"
    When I dispatch the keys "f Tab"
    Then the Windows bottlenecks confirmation is at Yes answer
    When the Windows bottlenecks confirmation fixes with ok outcome
    Then the rendered screen contains "Fixed 4 bottleneck(s)"
    And the rendered screen contains "No bottlenecks detected"
    When the Windows bottlenecks fixture rescans to healthy findings
    Then the rendered screen contains "No bottlenecks detected"
    When I dispatch the keys "c"
    Then the overlay is closed

  Scenario: Standard mode displays elevation warning when fixing an admin bottleneck fails
    Given an isolated acceptance workspace
    And a Windows bottlenecks fixture in standard mode
    When I dispatch the keys "a f Tab"
    Then the Windows bottlenecks confirmation is at Yes answer
    When the Windows bottlenecks confirmation fixes with partial-admin-error outcome
    Then the rendered screen contains "run as Administrator for [Admin] items"
    When I dispatch the keys "Esc"
    Then the overlay is closed
