Feature: Teaching one step of the lesson

  Scenario: The first step teaches F with the left index
    Given a new player with no progress
    When the player taps the key of the step
    Then the step is validated

  Scenario: A second tap checks the key sticks
    Given the first key is taught
    When the player taps the key of the step
    Then the step is checked

  Scenario: A third tap opens the drill
    Given the first key is checked
    When the player taps the key of the step
    Then the step is drilled

  Scenario: A wrong key holds the step
    Given a new player with no progress
    When the player taps a key of another step
    Then the step does not move

  Scenario: The lesson teaches every key of the home row
    Given a new player with no progress
    When the player walks the whole lesson
    Then every learned key is a home key
