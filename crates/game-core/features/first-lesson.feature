Feature: The first lesson

  Scenario: A new player starts on the first step
    Given a new player with no progress
    When the player taps the key of the step
    Then the step is validated

  Scenario: The first step teaches F with the left index
    Given a new player with no progress
    Then the step teaches F with the left index

  Scenario: The round of the first step stands one column
    Given the first round is played
    Then the round stands no unlearned column
