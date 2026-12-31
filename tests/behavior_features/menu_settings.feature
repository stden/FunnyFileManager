Feature: Options menu settings for the panels and terminal

  Background:
    Given an isolated acceptance workspace

  Scenario: Change the font size with its Options mnemonic and reopen the prompt
    When I dispatch the keys "F9 Alt+O z"
    Then the rendered screen contains "Font size in points"
    And the settings prompt value is "16"
    When I dispatch the keys "Ctrl+A"
    And I type the text "21"
    And I dispatch the keys "Enter"
    And I open the settings page "Font size"
    Then the settings prompt value is "21"

  Scenario: Changing the panel mode to Brief applies immediately and reports the change
    When I open the settings page "File panel modes"
    And I dispatch the keys "Ctrl+A"
    And I type the text "Brief"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Setting applied"

  Scenario: Changing the panel mode to Detailed applies immediately
    When I open the settings page "File panel modes"
    And I dispatch the keys "Ctrl+A"
    And I type the text "Detailed"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Setting applied"

  Scenario: Changing the image protocol to iterm2 applies immediately
    When I open the settings page "Image protocol"
    And I dispatch the keys "Ctrl+A"
    And I type the text "iterm2"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Setting applied"
    And the settings page "Image protocol" has value "iterm2"

  Scenario: Rejecting an invalid image protocol reports the allowed choices
    When I open the settings page "Image protocol"
    And I dispatch the keys "Ctrl+A"
    And I type the text "bogus"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Choose auto, halfblocks, iterm2, kitty, sixel"
    And the settings page "Image protocol" has value "auto"

  Scenario: Changing the panel mode to File links applies immediately
    When I open the settings page "File panel modes"
    And I dispatch the keys "Ctrl+A"
    And I type the text "File links"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "Setting applied"
    And the settings page "File panel modes" has value "File links"
