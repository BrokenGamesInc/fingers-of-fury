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
