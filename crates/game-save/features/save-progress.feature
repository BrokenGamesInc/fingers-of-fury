Feature: Saving a player's progress

  Scenario: Passing a lesson continues on the next one
    Given a player with no save
    When the player passes the home row
    Then the save continues on the top row

  Scenario: Replaying an earlier lesson keeps the furthest one
    Given a player whose save continues on the last row
    When the player passes the home row
    Then the save continues on the last row

  Scenario: A save reads back as it was written
    Given a player with no save
    When the player passes the top row
    And the save is written and read back
    Then the save continues on the last row
