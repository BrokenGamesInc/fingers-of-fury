Feature: Playing the game on the console

  Scenario: The game opens with its name
    Given a fresh console
    When the game is run on the console
    Then the game names itself

  Scenario: The opening line names the first key
    Given a fresh console
    When the game is run on the console
    Then the opening line names f

  Scenario: The game asks for a key
    Given a fresh console
    When the game is run on the console
    Then the game asks for a key

  Scenario: The game shows the score
    Given a fresh console
    When the player taps f
    Then the game shows the score

  Scenario: The game shows the taps left
    Given a fresh console
    When the player taps f
    Then the game shows the taps left

  Scenario: The first tap validates the key
    Given a fresh console
    When the player taps f
    Then the key is validated

  Scenario: A second tap checks the key
    Given a fresh console
    When the player taps ff
    Then the key is checked

  Scenario: A third tap opens the drill
    Given a fresh console
    When the player taps fff
    Then the drill is open

  Scenario: A full drill opens the round
    Given a fresh console
    When the player taps ffffffff
    Then the round is open

  Scenario: A key of another step does not teach this one
    Given a fresh console
    When the player taps jjjjjjjj
    Then the drill stays shut

  Scenario: An untaught byte is ignored
    Given a fresh console
    When the player taps zzzz
    Then the step keeps teaching

  Scenario: An upper case byte teaches the same key
    Given a fresh console
    When the player taps F
    Then the key is validated

  Scenario: The same taps draw the same lines
    Given a fresh console
    When the player taps fffff
    Then the game is the same when run again

  Scenario: The whole lesson can be played through
    Given a fresh console
    When the player answers every key the game asks for
    Then the lesson is passed

  Scenario: The built in bot plays the lesson with no player
    Given a fresh console
    When the game is run with the bot
    Then the bot passes the lesson

  Scenario: The bot walks every stage of a step
    Given a fresh console
    When the game is run with the bot
    Then the bot draws every stage

  Scenario: The bot walks every step of the lesson
    Given a fresh console
    When the game is run with the bot
    Then the bot draws every step

  Scenario: The bot does not run past its guard
    Given a fresh console
    When the game is run with the bot
    Then the bot finishes inside the guard

  Scenario: The game tells the player which keys do what
    Given a fresh console
    When the player taps ?
    Then the game lists its keys

  Scenario: A quit byte stops the game
    Given a fresh console
    When the player taps .
    Then the game stops

  Scenario: A restart byte starts the lesson again
    Given a fresh console
    When the player taps ff
    And the player taps !
    Then the game teaches the first key again

  Scenario: The drill counts the taps it takes
    Given a fresh console
    When the player taps fffffff
    Then the game shows a score above zero

  Scenario: A wrong key lowers the accuracy
    Given a fresh console
    When the player taps fffffjj
    Then the accuracy drops below one hundred

  Scenario: The game draws every stage of the step
    Given a fresh console
    When the player taps ffffffffffffffffffffffffffffffff
    Then the game draws the score stage

  Scenario: The game teaches the top row after the home row
    Given a fresh console
    When the game is run with the bot
    Then the game teaches a top row key

  Scenario: The game teaches every home row key
    Given a fresh console
    When the game is run with the bot
    Then the game teaches every home row key

  Scenario: The game teaches the bottom row last
    Given a fresh console
    When the game is run with the bot
    Then the game teaches a bottom row key

  Scenario: The game greets each lesson with its own keys
    Given a fresh console
    When the game is run with the bot
    Then the game greets three lessons

  Scenario: The last step of a lesson opens the word catch
    Given a fresh console
    When the player answers every key the game asks for
    Then the game opens the catch

  Scenario: The catch counts the letters it still owes
    Given a fresh console
    When the player answers every key the game asks for
    Then the catch counts its letters

  Scenario: A wrong letter in the catch holds the step
    Given a fresh console
    When the player answers every key the game asks for
    Then a wrong catch letter holds the step

  Scenario: The catch asks only keys the lesson teaches
    Given a fresh console
    When the game is run with the bot
    Then the catch asks a learned key

  Scenario: A quit byte is drawn before the game stops
    Given a fresh console
    When the player taps .
    Then the game draws the frame it stopped on

  Scenario: A saved top row lesson opens on the key it teaches
    Given a fresh console
    When a saved TopRow lesson is opened
    Then the game opens on the key it saved

  Scenario: A saved bottom row lesson opens on the key it teaches
    Given a fresh console
    When a saved Last lesson is opened
    Then the game opens on the key it saved
