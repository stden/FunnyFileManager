# Purpose: Verify Windows Performance & Power optimizations scanning, navigation, mouse, and confirmation flows.
Feature: Windows optimizations dialog
  As a user configuring Windows performance settings
  I want to browse tweaks, choose presets, preview confirmations, and refresh statuses safely
  So that no system setting changes without explicit confirmation

  Scenario: Safe preset, checklist toggling, revert confirmation, and refresh work end to end
    Given an isolated acceptance workspace
    And a Windows optimizations fixture in standard mode
    Then the rendered screen contains "Windows Optimizations"
    And the rendered screen contains "Standard user"
    When I dispatch the keys "Down Space s"
    Then the rendered screen contains "Safe preset selected (5 items)"
    When I dispatch the keys "a"
    Then the rendered screen contains "Apply Windows Optimizations"
    And the Windows optimizations modal shows "Apply" at No answer
    When I dispatch the keys "n"
    Then the rendered screen contains "Windows Optimizations"
    When I dispatch the keys "r Left Right Shift+Tab"
    Then the rendered screen contains "Revert Windows Optimizations"
    Then the Windows optimizations modal shows "Revert" at Yes answer
    When I dispatch the keys "Tab"
    Then the Windows optimizations modal shows "Revert" at No answer
    When I dispatch the keys "Tab"
    Then the Windows optimizations modal shows "Revert" at Yes answer
    When the Windows optimizations confirmation runs with ok outcome
    Then the rendered screen contains "Reverted 5 optimization(s)"
    When the Windows optimizations fixture refreshes statuses
    Then the rendered screen contains "Refreshed Windows optimization statuses"
    When I dispatch the keys "c"
    Then the overlay is closed

  Scenario: Raw registry/powercfg parsing, admin mode, keyboard buttons, mouse, and errors
    Given an isolated acceptance workspace
    And a Windows optimizations raw probe fixture for profile optimized in admin mode
    Then the rendered screen contains "Administrator"
    And the rendered screen contains "optimized"
    When I dispatch the keys "Shift+Tab Left Left Left Enter"
    Then the rendered screen contains "Safe preset selected (5 items)"
    When I dispatch the keys "Right Enter"
    Then the rendered screen contains "Apply Windows Optimizations"
    When I click Windows optimizations button 1
    Then the rendered screen contains "Windows Optimizations"
    When I click Windows optimizations row 0
    And I click Windows optimizations row 3
    And I click Windows optimizations row 99
    And I dispatch the keys "Up Up Up Up Up Up Down Enter"
    And I click Windows optimizations button 2
    Then the rendered screen contains "Revert Windows Optimizations"
    When I dispatch the keys "F10"
    Then the rendered screen contains "Windows Optimizations"
    When I click Windows optimizations button 1
    And I dispatch the keys "Tab"
    Then the Windows optimizations modal shows "Apply" at Yes answer
    When the Windows optimizations confirmation runs with raw-ok outcome
    Then the rendered screen contains "Applied"
    When I dispatch the keys "r Tab"
    And the Windows optimizations confirmation runs with error outcome
    Then the rendered screen contains "simulated registry error"
    When I click Windows optimizations button 0
    And I click Windows optimizations button 3
    Then the overlay is closed

  Scenario: Raw error confirmation, keyboard Enter on each button, and empty-selection guard
    Given an isolated acceptance workspace
    And a Windows optimizations raw probe fixture for profile optimized in admin mode
    When I dispatch the keys "r Tab"
    And the Windows optimizations confirmation runs with raw-err outcome
    Then the rendered screen contains "simulated failure"
    When I dispatch the keys "Enter"
    And I dispatch the keys "Up Space Down Down Down Down Space a"
    Then the rendered screen contains "No optimizations selected"
    When I dispatch the keys "Down Down Down Enter"
    Then the rendered screen contains "Safe preset selected"
    When I dispatch the keys "Down Enter"
    Then the rendered screen contains "Apply Windows Optimizations"
    When I dispatch the keys "Esc Right Right Enter"
    Then the overlay is closed

  Scenario: Administrator privilege hint works cleanly
    Given an isolated acceptance workspace
    And a Windows optimizations fixture in standard mode
    When I dispatch the keys "Down Down Down Down Down Down Space a Tab"
    Then the Windows optimizations modal shows "Apply" at Yes answer
    When the Windows optimizations confirmation runs with admin-error outcome
    Then the rendered screen contains "run as Administrator"
    When I dispatch the keys "Esc"
    Then the overlay is closed
