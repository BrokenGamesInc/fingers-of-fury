Feature: Passing a lesson

  Scenario: A full drill opens the round
    Given the first key is drilled
    When the player finishes the drill
    Then the round is played

  Scenario: A partial drill does not open the round
    Given the first key is drilled
    When the player taps the key of the step
    Then the drill is still open

  Scenario: A won round scores the step
    Given the first round is played
    When the player taps the key of the step
    Then the step is scored

  Scenario: Walking the lesson scores every step
    Given a new player with no progress
    When the player walks the whole lesson
    Then every step of the lesson is scored

  Scenario: A scored lesson with a clear wall passes
    Given a new player with no progress
    When the player walks the whole lesson
    Then the lesson is passed

  Scenario: A fresh lesson is not passed
    Given a new player with no progress
    Then the lesson is not passed

  Scenario: The top row follows the home row
    Given a new player with no progress
    Then the top row is the next lesson

  Scenario: The scored step holds until the round is played
    Given the first round is played
    When the player taps the key of the step
    Then the step is scored

  Scenario: A scored step asks the key of the step it opens
    Given the first step is scored
    Then the lesson asks for the next key

  Scenario: A full wall stands on a fresh board
    Given a fresh block breaker
    Then the wall is full

  Scenario: A round asks a key the player learned
    Given a new player with no progress
    When the player walks the whole lesson
    Then the round asks a learned key
