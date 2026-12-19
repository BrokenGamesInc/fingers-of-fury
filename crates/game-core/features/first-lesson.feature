Feature: First lesson teaches home keys

  Scenario: New player starts lesson one and learns the home keys
    Given a new player with no progress
    When they start the first lesson
    Then they see F and J as home keys
