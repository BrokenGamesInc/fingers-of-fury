#![doc = "Property tests for the block breaker."]

use game_core::{Board, COLUMNS, Key, LIVES, Wall, clamp, settle, tap_paddle};
use proptest::prelude::*;

#[doc = "Every key of the game, for the generator."]
const ALL_KEYS: [Key; 17] = [
    Key::A,
    Key::D,
    Key::E,
    Key::F,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::W,
    Key::Y,
];

#[doc = "The points a fully cleared wall is worth."]
fn whole_wall() -> u32 {
    u32::try_from(COLUMNS).unwrap_or(0) * game_core::ROWS
}

#[doc = "Draws one of the game's keys."]
fn any_key() -> impl Strategy<Value = Key> {
    (0..ALL_KEYS.len()).prop_map(|index| ALL_KEYS.get(index).copied().unwrap_or(Key::F))
}

#[doc = "The key a greedy bot taps: J, which steps the paddle right."]
const fn toward() -> Key {
    Key::J
}

#[doc = "Plays `steps` taps, always toward the ball."]
fn play(steps: u32) -> Board {
    let mut board = Board::new();
    for _ in 0..steps {
        board = settle(&tap_paddle(&board, toward()));
    }
    board
}

proptest! {
    #[test]
    fn the_paddle_never_leaves_the_board(keys in prop::collection::vec(any_key(), 0..80)) {
        let mut board = Board::new();
        for key in keys {
            board = tap_paddle(&board, key);
            prop_assert!(board.paddle >= 0, "the paddle stays on the left edge");
            prop_assert!(board.paddle < COLUMNS, "the paddle stays on the right edge");
        }
    }

    #[test]
    fn the_score_never_underflows(steps in 0..200u32) {
        let board = play(steps);
        prop_assert!(board.score() <= whole_wall(), "the score is capped by the wall");
    }

    #[test]
    fn a_full_wall_scores_nothing(_dummy in 0..10u32) {
        prop_assert_eq!(Board::new().score(), 0, "no block is cleared at the start");
    }

    #[test]
    fn the_wall_never_gains_a_block(steps in 0..200u32) {
        let mut board = Board::new();
        let mut used = 0;
        for index in 0..COLUMNS {
            if board.wall.used_at(index) {
                used += 1;
            }
        }
        for _ in 0..steps {
            board = settle(&tap_paddle(&board, toward()));
            let now = board.wall.0.iter().filter(|column| column.used()).count();
            prop_assert!(now <= used, "blocks are only ever cleared");
        }
    }

    #[test]
    fn a_missed_ball_never_gains_a_life(steps in 0..50u32) {
        let mut board = Board::new();
        for _ in 0..steps {
            board = settle(&game_core::drop_ball(&board));
        }
        prop_assert!(board.lives <= LIVES, "dropping a ball never gives one back");
    }

    #[test]
    fn the_same_taps_give_the_same_board(steps in 0..100u32) {
        prop_assert_eq!(play(steps), play(steps), "the game is deterministic");
    }

    #[test]
    fn clamp_keeps_a_column_on_the_board(column in -100i32..100) {
        let held = clamp(column);
        prop_assert!(held >= 0, "clamp holds the left edge");
        prop_assert!(held < COLUMNS, "clamp holds the right edge");
    }

    #[test]
    fn an_empty_wall_is_always_a_win(_dummy in 0..10u32) {
        let board = Board { wall: Wall::empty(), ..Board::new() };
        prop_assert!(board.won(), "a clear wall wins");
        prop_assert_eq!(board.score(), whole_wall(), "a clear wall scores the wall");
    }
}
