# Purpose: Verify Christmas & New Year effects commands, startup seasonality, ticker, themes, and studio modal.
Feature: Holiday effects and studio modal
  As a FunnyFileManager user
  I want seasonal snowfall, garland, fireworks, and a holiday effects studio
  So that I can enjoy and control festive effects interactively

  Scenario: Seasonal startup, all holiday commands, and error usages work cleanly
    Given an isolated acceptance workspace
    And holiday live startup initializes
    And holiday startup runs for month 12 day 25 with override ""
    Then the active holiday mode is "Festive All" with intensity "Normal"
    And a holiday firework burst is active
    When I type characters ":snow blizzard"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Festive All" with intensity "Blizzard"
    And the rendered screen contains "Holiday intensity: Blizzard"
    When I type characters ":snow"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Snowfall" with intensity "Blizzard"
    When I type characters ":holiday burst"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Festive All" with intensity "Blizzard"
    And a holiday firework burst is active
    When I type characters ":holiday toggle"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Off" with intensity "Blizzard"
    When I type characters ":holiday toggle"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Festive All" with intensity "Blizzard"
    When I type characters ":snow off"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Off" with intensity "Blizzard"
    When I type characters ":holiday gentle"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Festive All" with intensity "Gentle"
    When I type characters ":holiday off"
    And I dispatch the keys "Enter"
    When I type characters ":holiday burst"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Fireworks" with intensity "Gentle"
    When I type characters ":holiday garland"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Garland" with intensity "Gentle"
    When I type characters ":newyear"
    And I dispatch the keys "Enter"
    Then the active holiday mode is "Fireworks" with intensity "Gentle"
    When I type characters ":newyear burst"
    And I dispatch the keys "Enter"
    Then a holiday firework burst is active
    When I type characters ":christmas badarg"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "christmas takes no arguments"
    When I type characters ":snow badarg"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "snow [gentle|normal|blizzard|off]"
    When I type characters ":newyear badarg"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "newyear [burst|off|gentle|normal|blizzard]"
    When I type characters ":holiday badarg"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "holiday [festive|snow|garland|fireworks|off|toggle"
    When I type characters ":snow one two"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "snow [gentle|normal|blizzard|off]"
    When I type characters ":newyear one two"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "newyear [burst|off|gentle|normal|blizzard]"
    When I type characters ":christmas one two"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "christmas takes no arguments"
    When I type characters ":holiday one two"
    And I dispatch the keys "Enter"
    Then the rendered screen contains "holiday [festive|snow|garland|fireworks|off|toggle"

  Scenario: F9 menu, studio keyboard and mouse controls, ticker, bursts, and calendar greetings
    Given an isolated acceptance workspace
    And holiday startup runs for month 7 day 1 with override ""
    Then the active holiday mode is "Off" with intensity "Normal"
    When I open holiday studio from the F9 menu
    Then the holiday studio dialog is open
    And the active holiday mode is "Festive All" with intensity "Normal"
    When I dispatch the keys "Esc"
    Then the overlay is closed
    When I type characters ":holiday"
    And I dispatch the keys "Enter"
    Then the holiday studio dialog is open
    And the rendered screen contains "Christmas & New Year Studio"
    When I dispatch the keys "Up k Left Shift+Tab Right Tab i 2 3 Space 4 5 x"
    Then the active holiday mode is "Off" with intensity "Blizzard"
    When I click holiday studio row 2
    Then the active holiday mode is "Garland" with intensity "Blizzard"
    When I click holiday studio button 1
    Then the active holiday mode is "Garland" with intensity "Gentle"
    When I click holiday studio button 0
    Then the active holiday mode is "Festive All" with intensity "Gentle"
    And a holiday firework burst is active
    When I click holiday studio button 2
    Then the overlay is closed
    And the rendered screen contains "Holiday effects: Festive All (Gentle)"
    When I advance holiday animation by 19 ticks
    Then no holiday firework burst is active
    When live holiday animation ticks through the event loop
    Then no holiday firework burst is active
    When I type characters ":holiday burst"
    And I dispatch the keys "Enter"
    Then a holiday firework burst is active
    When I advance holiday animation by 2 ticks
    When holiday studio opens with calendar date month 12 day 31
    Then the rendered screen contains "New Year's Eve!"
    When holiday studio opens with calendar date month 1 day 1
    Then the rendered screen contains "Happy New Year!"
    When holiday studio opens with calendar date month 12 day 10
    Then the rendered screen contains "Holiday Season Countdown"
    When holiday studio opens with calendar date month 1 day 10
    Then the rendered screen contains "Winter Wonderland"
    When holiday studio opens with calendar date month 7 day 4
    Then the rendered screen contains "Holiday Effects Studio"
    When I dispatch the keys "q"
    Then the overlay is closed

  Scenario: Holiday visuals adapt across color themes, console view, and terminal resizes
    Given an isolated acceptance workspace
    And holiday startup runs for month 12 day 25 with override ""
    When I open the settings page "Colors"
    And I dispatch the keys "Ctrl+A"
    And I type the text "black"
    And I dispatch the keys "Enter"
    And I advance holiday animation by 3 ticks
    When I open the settings page "Colors"
    And I dispatch the keys "Ctrl+A"
    And I type the text "gray"
    And I dispatch the keys "Enter"
    And I advance holiday animation by 15 ticks
    When I dispatch the keys "Ctrl+O"
    And I advance holiday animation by 2 ticks
    And I dispatch the keys "Ctrl+O"
    When I type characters ":christmas"
    And I dispatch the keys "Enter"
    And I advance holiday animation by 2 ticks
    When I queue a terminal resize to 44 by 11
    And I process the queued input
    Then the holiday studio dialog is open
    When I queue a terminal resize to 20 by 8
    And I process the queued input
    When I queue a terminal resize to 10 by 4
    And I process the queued input
    When I queue a terminal resize to 120 by 30
    And I process the queued input
    And I dispatch the keys "Enter"
    Then the overlay is closed
