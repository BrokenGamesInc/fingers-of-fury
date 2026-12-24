Feature: Learning a pair of keys and fighting with them

  Scenario: A wrong key never blocks the right one
    Given a sparring fight with a foe on the field
    When the player presses a wrong key
    And the player presses the key the foe wants
    Then the key counts

  Scenario: Training goes from explaining to testing to sparring to the arcade
    Given a new game
    When the player presses space
    Then the keys are being explained
    When the player rests both fingers and tries each key
    Then the keys are being tested
    When the player answers every prompt
    And the player presses space
    Then the player is sparring
    When a sharp player fights to the end
    And the player presses space
    Then the player is in the arcade

  Scenario: The game starts with one key from the menu
    Given a new game
    When the player presses tab
    Then the player is in the arcade

  Scenario: Keeping the first key down while pressing the second
    Given a new game
    When the player presses space
    And the player holds both resting keys
    Then the first key is being explained

  Scenario: A failed test goes back to the explanation
    Given a new game
    When the player presses space
    And the player rests both fingers and tries each key
    And the player keeps pressing one key
    And the player presses space
    Then the keys are being explained

  Scenario: Escape goes back to the menu
    Given a new game
    When the player presses space
    And the player presses escape
    Then the menu is showing

  Scenario: A key struck as the run ends does not skip the report
    Given a new game
    When the player presses tab
    And the player does nothing until the run ends
    And the player presses space
    Then the report is showing

  Scenario: F and J pick a game on the menu
    Given a new game
    When the player presses J
    And the player presses tab
    Then the mini game is showing

  Scenario: Turning the games round comes back to the first
    Given a new game
    When the player presses J
    And the player presses F
    And the player presses tab
    Then the player is in the arcade

  Scenario: Training belongs to every game
    Given a new game
    When the player presses J
    And the player presses space
    Then the keys are being explained

  Scenario: Escape leaves a mini game and the menu remembers it
    Given a new game
    When the player presses J
    And the player presses tab
    And the player presses escape
    And the player presses tab
    Then the mini game is showing
