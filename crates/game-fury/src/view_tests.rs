#![doc = "Tests for the board a frame draws."]

use crate::view::{View, board_of, standing, stood, view_of};
use game_core::{Board, Key, Lesson, Wall};

#[doc = "A wall where every block still stands."]
fn full() -> Wall {
    Wall::full()
}

#[doc = "A wall where no block stands."]
fn empty() -> Wall {
    Wall::empty()
}

#[doc = "The wall a fresh round stands on."]
fn fresh() -> Wall {
    Board::new().wall
}

#[test]
fn the_stood_list_says_true_for_every_block_that_stands() {
    assert_eq!(stood(full()), [true; 7], "a full wall stands in all seven columns");
}

#[test]
fn the_stood_list_says_false_for_every_block_that_has_gone() {
    assert_eq!(stood(empty()), [false; 7], "an empty wall stands in no column");
}

#[test]
fn a_cleared_wall_says_false_only_where_its_block_went() {
    let wall = full().cleared(3);
    let stood = stood(wall);
    assert!(!stood[3], "the cleared column stands in nothing");
    assert!(stood[0] && stood[6], "the columns either side still stand");
}

#[test]
fn the_stood_list_agrees_with_the_wall_column_by_column() {
    for column in 0..7 {
        let cleared = full().cleared(column);
        assert!(!standing(cleared, column), "column {column} of a cleared wall stands in nothing");
        assert!(standing(full(), column), "column {column} of a full wall stands");
    }
}

#[test]
fn a_view_carries_the_board_it_was_read_from() {
    let board = Board::new();
    let view = board_of(&board);
    assert_eq!(view.paddle, board.paddle, "the view carries the paddle column");
    assert_eq!(view.ball, board.ball.column, "the view carries the ball column");
    assert_eq!(view.fallen, board.ball.fallen, "the view carries whether the ball fell");
    assert_eq!(view.lives, board.lives, "the view carries the lives");
}

#[test]
fn a_fresh_lesson_draws_a_full_wall() {
    let lesson = Lesson::new();
    assert_eq!(stood(view_of(&lesson).wall), [true; 7], "a fresh lesson opens on a full wall");
}

#[test]
fn a_lesson_that_has_broken_through_draws_what_is_left() {
    let mut played = Lesson::new();
    played.tap(Key::F);
    let view = view_of(&played);
    assert_eq!(view.wall, fresh(), "a step tap does not break the wall");
}

#[test]
fn a_view_is_a_plain_copy_of_the_board_it_was_read_from() {
    let board = Board::new();
    let drawn: View = board_of(&board);
    let again: View = board_of(&board);
    assert_eq!(drawn, again, "reading the same board twice draws the same view");
}
