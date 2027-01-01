Feature: Color themes, NO_COLOR mode, and 256-color quantization

  Background:
    Given an isolated acceptance workspace

  Scenario: Opening Colors lists classic colors and built-in themes and applies light immediately
    When I open the settings page "Colors"
    Then the rendered screen contains "blue"
    And the rendered screen contains "dos-navigator"
    And the rendered screen contains "midnight-commander"
    And the rendered screen contains "light"
    And the rendered screen contains "high-contrast"
    When I choose the "light" theme from Colors
    Then the rendered screen contains "Setting applied"
    And the rendered screen uses background color "#f5f5f5"

  Scenario: NO_COLOR mode removes all explicit colors and marks active highlights as reversed
    Given the terminal requests NO_COLOR mode
    Then no rendered cell carries an explicit color
    And the rendered screen marks highlighted controls with the reversed attribute

  Scenario: A color theme preserves image pixel colors in quick view and viewer
    Given a PNG image named "photo.png" with size 2 by 1
    And the "light" theme is active
    When I dispatch the keys "Ctrl+Q"
    And the image preview finishes loading
    Then the right quick view shows "photo.png" as a 2 by 1 image
    And the image is rendered in its original color
    And the rendered screen uses background color "#f5f5f5"
    When I dispatch the keys "F3"
    And the image preview finishes loading
    Then the overlay is the viewer
    And the image is rendered in its original color
    When I dispatch the keys "Esc"
    Then the overlay is closed
    And the rendered screen uses background color "#f5f5f5"

  Scenario: A 256-color terminal quantizes custom RGB theme colors to 256-color indices
    Given a workspace theme file "ocean.yaml" with panel background "#002b36"
    And the terminal is limited to 256 colors
    When I choose the "ocean" theme from Colors
    Then the rendered screen contains "Setting applied"
    And the rendered screen uses indexed color 234
