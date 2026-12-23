# Changelog

## [Unreleased]

### Added

- The game, rebuilt from scratch: 15 levels over all three letter rows, two new keys each.
- An arcade run through the levels, each three waves and a boss, in three worlds with their own
  boss and more speed, ending in a win after level 15.
- A level picker on the menu, moved with the arrow keys.
- Five sorts of attacker, a bonus for close hits, combos, a fury sweep on Space, lives and ranks.
- Training that explains the keys and fingers, tests them and spars.
- Saved progress and best score for each starting level.
- Generated sound effects, with F2 to mute.

### Removed

- The console front end, the game-shell crate, the three row lessons, the menu, levels, options and credits pages.

### Fixed

- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
