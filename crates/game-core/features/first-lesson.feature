Feature: First lesson teaches home keys

  Scenario: New player starts lesson one and learns the home keys
    Given a new player with no progress
    When they start the first lesson
    Then they see F and J as home keys

  Scenario: Completing the home-row drill opens the paddle stage
    Given a new player with no progress
    When they complete the home-row drill
    Then the paddle stage is unlocked

  Scenario: Completing the paddle mini-game finishes the slice
    Given a player on the paddle stage
    When they complete the paddle mini-game
    Then the slice is complete
