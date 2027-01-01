# Purpose: Verify built-in and user YAML themes apply immediately, persist
# across restarts, revert cleanly to classic colors, and report broken or
# missing theme configuration.
Feature: Color themes
  Scenario: Choosing a built-in theme applies immediately and persists across restart
    Given a TUI workspace
    When I open the TUI on the workspace settings at 160 by 30
    And I press "F9 Alt+O l"
    Then the screen contains "blue"
    And the screen contains "dos-navigator"
    And the screen contains "midnight-commander"
    And the screen contains "light"
    And the screen contains "high-contrast"
    When I press "Down Down Down Down Down Down Down Enter"
    Then the screen contains "Setting applied"
    And the screen uses background color "#f5f5f5"
    When I press "Shift+F9"
    Then one screen line contains "Setup saved to" and then "settings.yaml"
    And the workspace settings file "settings.yaml" contains:
      """
      theme: light
      """
    When I press "F10 Enter"
    Then the TUI exits successfully
    When I reopen the TUI on the workspace settings at 160 by 30
    Then the screen uses background color "#f5f5f5"

  Scenario: A user YAML theme appears in Colors, applies immediately, and persists
    Given a TUI workspace
    And the workspace theme file "ocean.yaml" holds:
      """
      name: ocean
      base: midnight-commander
      colors:
        panel_bg: "#002b36"
        panel_file: "#93a1a1"
      """
    When I open the TUI on the workspace settings at 160 by 30
    And I press "F9 Alt+O l"
    Then the screen contains "ocean"
    When I press "End Enter"
    Then the screen contains "Setting applied"
    And the screen uses background color "#002b36"
    When I press "Shift+F9"
    Then one screen line contains "Setup saved to" and then "settings.yaml"
    And the workspace settings file "settings.yaml" contains:
      """
      theme: ocean
      """
    When I press "F10 Enter"
    Then the TUI exits successfully
    When I reopen the TUI on the workspace settings at 160 by 30
    Then the screen uses background color "#002b36"

  Scenario: Switching from a theme back to a classic color saves theme classic
    Given a TUI workspace
    And the workspace settings file "settings.yaml" holds:
      """
      theme: light
      """
    When I open the TUI on the workspace settings at 160 by 30
    Then the screen uses background color "#f5f5f5"
    When I press "F9 Alt+O l Home Down Enter"
    Then the screen contains "Setting applied"
    And the screen does not use background color "#f5f5f5"
    And the screen uses background color "#000000"
    When I press "Shift+F9"
    Then one screen line contains "Setup saved to" and then "settings.yaml"
    And the workspace settings file "settings.yaml" contains:
      """
      theme: classic
      options:
        Colors: black
      """

  Scenario: A broken user theme file is reported while valid themes still load
    Given a TUI workspace
    And the workspace theme file "broken.yaml" holds:
      """
      name: broken-theme
      colors:
        panel_bg: not-a-color
      """
    And the workspace theme file "ocean.yaml" holds:
      """
      name: ocean
      colors:
        panel_bg: "#002b36"
      """
    When I open the TUI on the workspace settings at 160 by 30
    Then the screen contains "Themes:"
    And the screen contains "broken.yaml"
    And the screen contains "panel_bg"
    When I press "F9 Alt+O l"
    Then the screen contains "ocean"
    And the screen does not contain "broken-theme"

  Scenario: A missing configured theme is reported on startup without failing
    Given a TUI workspace
    And the workspace settings file "settings.yaml" holds:
      """
      theme: vanished
      """
    When I open the TUI on the workspace settings at 160 by 30
    Then the screen contains 'Themes: theme "vanished" is not available'
    And the screen uses background color "#000080"
