Feature: Playing the block breaker

  Scenario: The paddle starts under the first block
    Given a fresh block breaker
    When the game starts
    Then the paddle sits under the ball

  Scenario: A correct tap moves the paddle to the next column
    Given a fresh block breaker
    And the paddle sits left of the ball
    When the player taps the key that reaches right
    Then the paddle moves one column toward the ball

  Scenario: A wrong tap moves the paddle the wrong way
    Given a fresh block breaker
    And the paddle sits left of the ball
    When the player taps the key that reaches left
    Then the paddle moves away from the ball

  Scenario: Hitting a block clears it
    Given a fresh block breaker
    When the paddle settles under the ball
    Then that block is cleared

  Scenario: Clearing every block wins the round
    Given a block breaker with one block left
    When the player clears it
    Then the round is won

  Scenario: Missing the ball loses a life
    Given a block breaker with the ball in play
    When the ball falls past the paddle
    Then one life is gone

  Scenario: A board with no lives left is lost
    Given a block breaker with no lives left
    Then the board is already lost
