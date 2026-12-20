Feature: Scoring a run

  Scenario: A clean run scores every correct tap
    Given a player who tapped 20 keys correctly
    When the run is scored
    Then the score is 20
    And the accuracy is 100

  Scenario: Wrong taps lower the accuracy
    Given a player who tapped 10 keys correctly and missed 10
    When the run is scored
    Then the accuracy is 50

  Scenario: A run scores nothing
    Given a player who tapped nothing
    When the run is scored
    Then the score is 0
    And the accuracy is 0

  Scenario: A streak counts only unbroken correct taps
    Given a player who tapped 5 correctly then missed 1 then tapped 3 correctly
    When the run is scored
    Then the best streak is 5
