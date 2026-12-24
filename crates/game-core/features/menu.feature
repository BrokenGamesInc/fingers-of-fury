Feature: Finding the way from the main menu

  Scenario: A new player starts with the first two keys
    Given a player on the main menu
    When the player presses space
    Then the keys are being explained

  Scenario: The main menu opens the games and levels, and escape comes back
    Given a player on the main menu
    When the player presses J
    And the player presses J
    And the player presses space
    Then the menu is showing
    When the player presses escape
    Then the main menu is showing

  Scenario: Every level is open to a new player
    Given a player on the main menu
    When the player presses J
    And the player presses J
    And the player presses space
    And the player moves to the last level
    And the player presses tab
    Then the player is on the last level

  Scenario: The training page asks for more typing before it judges
    Given a player on the main menu
    When the player presses J
    And the player presses J
    And the player presses J
    And the player presses space
    Then the training page has nothing to say yet
