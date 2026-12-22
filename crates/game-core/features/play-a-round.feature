Feature: Playing a round of a lesson

  Scenario: A tap that does not close on the ball costs a life
    Given a round of the home keys is open
    When the player taps a key that does not close on the ball
    Then the round has lost one life

  Scenario: Three lost balls send the player back to the drill
    Given a round of the home keys is open
    When the player loses every ball
    Then the step is back at its drill

  Scenario: The ball always sits over a block that stands
    Given a round of the home keys is open
    When the player follows the keys the round asks, with a miss now and then
    Then the ball is over a block that stands

  Scenario: A finished lesson ignores more taps
    Given a finished lesson
    When the player taps a key
    Then the lesson is left as it was
