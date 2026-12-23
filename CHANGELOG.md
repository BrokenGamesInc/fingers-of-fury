# Changelog

## [Unreleased]

### Added

- The game, rebuilt from scratch, over the home row: F J, D K, S L, A semicolon and G H.
- An arcade run of stages, each three waves and a boss, with new keys and more speed each stage.
- Five sorts of attacker, a bonus for close hits, combos, a fury sweep on Space, lives and ranks.
- Training that explains the keys and fingers, tests them and spars.
- Saved progress and best score for each starting lesson.
- Generated sound effects, with F2 to mute.

### Removed

- The console front end, the game-shell crate, the three row lessons, the menu, levels, options and credits pages.

### Fixed

- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
