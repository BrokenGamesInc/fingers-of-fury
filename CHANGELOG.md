# Changelog

## [Unreleased]

### Added

- Pure lesson logic in game-core: home keys drill of 20 taps, then a paddle stage of 20 taps, wrong keys never counting.
- The finger-of-fury executable: a console front end that reads F and J taps and prints the running lesson state.

- game-save crate: one shared save file (best score, lesson reached) read and written by both front ends.
- Window front end: menu, levels, options, credits and results pages, an on-screen keyboard with the asked key lit in its finger colour, mouse presses on menu rows, and a settings.txt beside the save file.
- Console commands `.` (quit), `!` (restart) and `?` (help); Esc and Ctrl-C also quit. Letters are never commands.

### Changed

- A wrong tap now costs a life, and three lost balls send the player back to the drill.
- Lessons only ask keys already taught: top row order is R U E I W O Q P T Y, bottom row order is V M C N X B Z.
- The window options are WINDOW and LAYOUT only; the SOUND and MUSIC rows had no effect and were removed.

### Fixed

- The window front end drew nothing after a key press until the mouse moved.
- Counts of 100 or more drew as zero in the window front end.

- scripts/workspace.py wrote CRLF paths on Windows, so unsafe.sh, purity.sh and levels.sh read paths with a trailing carriage return.
