Feature: The first two keys

  Scenario: The player places both pointing fingers
    Given a new game
    When the player presses space
    And the player taps f
    And the player taps j
    And the player holds f and j together
    And the player presses space
    Then a star round is running

  Scenario: A player who reads the letters passes
    Given a player at the first star
    When the player always presses the letter of the star
    Then the lesson is passed

  Scenario: Pressing only one key does not pass
    Given a player at the first star
    When the player presses only f
    Then the lesson is not passed

  Scenario: Alternating the two keys does not pass
    Given a player at the first star
    When the player alternates f and j
    Then the lesson is not passed

  Scenario: One slip does not fail the lesson
    Given a player at the first star
    When the player slips once and then reads the letters
    Then the lesson is passed

  Scenario: A failed lesson repeats only the last round
    Given a player at the first star
    When the player alternates f and j
    And the player presses space
    Then the last round is running again

  Scenario: Escape goes back to the title
    Given a player at the first star
    When the player presses escape
    Then the title is showing

  Scenario: Keeping the first key down while pressing the second
    Given a new game
    When the player presses space
    And the player holds f and j together
    And the player presses space
    Then a star round is running

  Scenario: Pressing only one key does not pass the last round
    Given a player at the last round
    When the player presses only f
    Then the lesson is failed
