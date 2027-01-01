# Purpose: Verify Windows OpenSource Alternatives advisor scanning, details, export, mouse, and install flow.
Feature: Windows OpenSource alternatives advisor
  As a user auditing installed software for open-source alternatives
  I want to browse, filter, inspect details, export reports, and install replacements safely
  So that proprietary apps and winget actions are reviewed before execution

  Scenario: Browse replaceable apps, inspect details, cycle filters, export markdown, and confirm install
    Given an isolated acceptance workspace
    And a Windows OpenSource advisor fixture inventory
    Then the rendered screen contains "Windows OpenSource Alternatives"
    And the Windows OpenSource screen mode is List with filter Replaceable
    And the rendered screen contains "Adobe Photoshop -> GIMP"
    When I dispatch the keys "Down PageDown Home End Up j k PageUp"
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When I dispatch the keys "Enter"
    Then the Windows OpenSource screen mode is Detail with filter Replaceable
    And the rendered screen contains "Primary FOSS"
    And the rendered screen contains "Alternative:"
    When I dispatch the keys "Backspace"
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When I dispatch the keys "Home i Left Right i"
    Then the Windows OpenSource screen mode is ConfirmInstall with filter Replaceable
    And the Windows OpenSource install confirmation is at No answer
    When I dispatch the keys "Esc"
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When I dispatch the keys "i Tab"
    Then the Windows OpenSource install confirmation is at Yes answer
    When the Windows OpenSource confirmation installs with tools-ok outcome
    Then the rendered screen contains "Installed GIMP (GIMP.GIMP) via winget"
    When I dispatch the keys "e"
    Then the rendered screen contains "Saved OpenSource report"
    And the active panel contains an exported markdown file matching "OpenSource Replacement"
    When I dispatch the keys "Tab"
    Then the Windows OpenSource screen mode is List with filter OpenSource
    And the rendered screen contains "Git 2.47"
    When I dispatch the keys "Enter"
    Then the Windows OpenSource screen mode is Detail with filter OpenSource
    And the rendered screen contains "Already OpenSource"
    When I dispatch the keys "b"
    And I dispatch the keys "i"
    Then the rendered screen contains "Selected item has no automated winget"
    When I dispatch the keys "f End"
    Then the Windows OpenSource screen mode is List with filter All
    And the rendered screen contains "Custom Audio Driver"
    When I dispatch the keys "Enter"
    Then the Windows OpenSource screen mode is Detail with filter All
    And the rendered screen contains "specialized component"
    When I dispatch the keys "Esc c"
    Then the overlay is closed

  Scenario: Mouse interactions, compact Detail screens, manual web install, cancellation, and errors
    Given an isolated acceptance workspace
    And a Windows OpenSource advisor fixture inventory
    When I click Windows OpenSource row 0
    And I click Windows OpenSource row 99
    And I click Windows OpenSource row 4
    And I click Windows OpenSource row 4
    Then the Windows OpenSource screen mode is Detail with filter Replaceable
    When I queue a terminal resize to 42 by 14
    And I process the queued input
    When I queue a terminal resize to 120 by 30
    And I process the queued input
    When I click Windows OpenSource button 1
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When I dispatch the keys "Home Down Down Down Down Down"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "manual / web install"
    When I click Windows OpenSource button 0
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When I dispatch the keys "Home"
    And I click Windows OpenSource button 2
    Then the Windows OpenSource screen mode is ConfirmInstall with filter Replaceable
    When I click Windows OpenSource button 1
    Then the rendered screen contains "Installation cancelled"
    When I dispatch the keys "Home i Tab"
    And the Windows OpenSource confirmation installs with tools-error outcome
    Then the rendered screen contains "winget"
    When I dispatch the keys "i Tab"
    And the Windows OpenSource confirmation installs with error outcome
    Then the rendered screen contains "winget blocked for GIMP.GIMP"
    When I click Windows OpenSource button 1
    And I click Windows OpenSource button 1
    And I click Windows OpenSource button 1
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When the Windows OpenSource advisor rescans an empty inventory
    Then the rendered screen contains "No installed apps match this filter"
    When the Windows OpenSource advisor rescans with the fixture scanner
    Then the Windows OpenSource screen mode is List with filter Replaceable
    When I click Windows OpenSource button 4
    Then the overlay is closed
