Feature: Teaching every row the game teaches

  Scenario: The home row lesson opens on F with the left index
    Given a new player with no progress
    Then the first step of the home row teaches F

  Scenario: The top row lesson opens on R with the left index
    Given the top row lesson is open
    Then the first step of the top row teaches R

  Scenario: The bottom row lesson opens on V with the left index
    Given the last lesson is open
    Then the first step of the last row teaches V

  Scenario: The home row lesson ends after nine steps
    Given a new player with no progress
    When the player walks the lesson they are on
    Then the lesson is scored on its last step

  Scenario: The top row lesson ends after ten steps
    Given the top row lesson is open
    When the player walks the lesson they are on
    Then the lesson is scored on its last step

  Scenario: The bottom row lesson ends after seven steps
    Given the last lesson is open
    When the player walks the lesson they are on
    Then the lesson is scored on its last step

  Scenario: Every key a lesson teaches sits on its own row
    Given a new player with no progress
    When the player walks the lesson they are on
    Then every learned key sits on the row it teaches
