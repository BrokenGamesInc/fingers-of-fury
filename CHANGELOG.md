# Changelog

## [Unreleased]

### Added

- The game, rebuilt from scratch, with five home row lessons: F J, D K, S L, A semicolon and G H.
- Each lesson explains the keys and fingers, tests them, spars, then fights for real.
- A side fight where typed letters knock out attackers, with combo, focus, lives, rank and a pace that follows the player.
- Saved progress and best score for each lesson.
- Generated sound effects, with F2 to mute.

### Removed

- The console front end, the game-shell crate, the three row lessons, the menu, levels, options and credits pages.

### Fixed

- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
