# Changelog

## [Unreleased]

### Added

- Pure lesson logic in game-core: home keys drill of 20 taps, then a paddle stage of 20 taps, wrong keys never counting.
- The finger-of-fury executable: a console front end that reads F and J taps and prints the running lesson state.

### Fixed

- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
