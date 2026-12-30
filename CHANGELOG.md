# Changelog

## [Unreleased]

### Added

- The game, rebuilt from scratch: 15 levels over all three letter rows, two new keys each.
- Finger Fight, an arcade run through the levels, each three waves and a boss, in three worlds with their own
  boss and more speed, ending in a win after level 15.
- Brick Dojo, a brick breaker: type the lane where the ball lands, with gifts, bombs, 15 walls and a
  stone guardian.
- Sky Raid, a formation shooter: type codes to throw stars, with diving crows, bombs, shelters and a
  paper dragon.
- Spirit Maze, a maze chase: letters turn the hero, with lanterns, four sorts of spirit, a way out at
  half the lamps and a hungry oni. The first two mazes ask for longer codes and are gentler.
- Game signs on the menu, picked with F and J, and a best score for each level of each game.
- A main menu: go on, games and levels, training, sound, full screen, credits and exit.
- Every level open from the start, with up to three stars in each game and a mark on the next one.
- Training made for each player: the game names mixed up, missed and slow keys, weak fingers and rows,
  then makes an exercise and a run of any game for them, with a report of before and now.
- Five sorts of attacker, a bonus for close hits, combos, a fury sweep on Space, lives and ranks.
- Lessons in any of the games: the keys and fingers explained, a test that needs both new keys, a
  practice round with no lives to lose, then one level. Passed tests are kept apart from won levels.
  A failed test says how many were right first time, names the keys to try again and teaches those.
- Space always starts with the lesson and Tab always goes straight to the game. A run stops for a lesson
  when the next level has keys not learned yet.
- Start new on the main menu: the lessons from the first two keys, with the old save kept in a copy.
- A warning on the main menu and the results when progress could not be saved, and another try on the way out.
- A pause: Esc holds a run, Space goes on and a second Esc leaves.
- A blank keyboard in every test until a slip, a daily warm-up over old keys, and scrolls of whole sentences.
- Two techniques in Finger Fight for clean typing: a sweep that throws attackers back and a twin strike.
- A fight that gets faster for early hits, and that a slip never slows down.
- Scrolls that ask for the newest keys while lessons remain.
- F3 to turn off flashes and shaking. That and the sound are kept in the save.
- An ending that says how many lessons are left, and gives every key only when all tests are passed.
- The space bar, taught with the thumbs in the first lesson and typed in every exercise.
- A style for each boss of Finger Fight, and punches or kicks by the finger that typed.
- Saved stars, typing habits and best score for each starting level, in the third version of the save.
- Generated sound effects, with F2 to mute.

### Removed

- The console front end, the game-shell crate, the three row lessons, the options page and the Dvorak layout.

### Fixed

- Brick Dojo takes the first key of a code typed twice as a slip.
- Spirit Maze gives nothing for a turn that is not shown.
- Sky Raid keeps the labels of bombs and the lantern clear of the other prompts.
- Calm mode stops blinking as well as flashes and shaking.
- Saves from the first version are taken in, a save that cannot be read is told and kept, a failed
  save holds the game open once, and two open games no longer overwrite each other.
- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
- scripts/release.sh made a lightweight tag, which git push --follow-tags leaves behind, so a release never started.
- The scripts that rewrite files wrote CRLF on Windows, so prose.sh refused the push after a release.
- scripts/wipe-history.sh dropped unpushed branches before it made the rollback bundle, and lost stashed work.
- scripts/commit.sh --amend undid the last commit when a later step failed.
- scripts/mutants-diff.sh and scripts/mutants-files.sh deleted the copies of a running job where pgrep is missing.
