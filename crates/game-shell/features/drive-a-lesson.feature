Feature: Driving a lesson from the console

  Scenario: A key byte reaches the lesson
    Given a fresh lesson
    When the player taps f
    Then the lesson has taught a key

  Scenario: A byte that names no key is ignored
    Given a fresh lesson
    When the player taps 1
    Then nothing is taught

  Scenario: An upper case byte names the same key
    Given a fresh lesson
    When the player taps F
    Then the lesson has taught a key

  Scenario: The end of the console ends the loop
    Given a fresh lesson
    When the console ends
    Then the loop stops

  Scenario: Driving draws once per byte
    Given a fresh lesson
    When the console sends fjdk and ends
    Then five frames are drawn

  Scenario: Driving asks for the first key before any tap
    Given a fresh lesson
    When the console sends f and ends
    Then the frame asks for f

  Scenario: A quit byte ends the loop
    Given a fresh lesson
    When the player taps .
    Then the loop stops

  Scenario: The letter x is a key, not a quit
    Given a fresh lesson
    When the player taps x
    Then the byte is read as a key

  Scenario: The letter r is a key, not a restart
    Given a fresh lesson
    When the player taps r
    Then the byte is read as a key

  Scenario: A help byte asks for help
    Given a fresh lesson
    When the player taps ?
    Then the loop asks for help

  Scenario: A restart byte starts the lesson again
    Given a lesson that has moved on
    When the player taps !
    Then the lesson is back at the start

  Scenario: The control byte ends the loop
    Given a fresh lesson
    When the player presses the control key
    Then the loop stops

  Scenario: The control byte stops the loop where the player was
    Given a lesson that has moved on
    When the player presses the control key
    Then the lesson is left where it was
