# Changelog

## [Unreleased]

### Added

- The game, rebuilt from scratch. Hand placement: two drawn hands, F and J with their bumps, then both keys held together.
- A real-time first lesson: stars fall in the F and J lanes, one key press catches each, and 80 percent caught passes.
- Generated sound effects, with F2 to mute.

### Removed

- The console front end, the game-shell crate, the three row lessons, the menu, levels, options and credits pages.

### Fixed

- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
