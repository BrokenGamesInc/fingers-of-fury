#![doc = "Tests for the keys a lesson's own round steers the paddle with."]

use super::*;
use crate::breaker::{steps_left, steps_right};
use crate::fresh::fresh;
use crate::keys::row_keys;
use crate::round::round_for;

#[doc = "The lesson on one row, with its round open on its first step."]
const fn at(id: LessonId) -> Lesson {
    let lesson = fresh(id);
    Lesson { stage: Stage::Game, board: round_for(FIRST), ..lesson }
}

#[doc = "The rows the game teaches, in the order a player meets them."]
const ROWS: [LessonId; 3] = [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last];

#[test]
fn each_row_steers_left_with_its_own_key() {
    for id in ROWS {
        let key = steer_left(id);
        assert!(row_has(id, key), "the left key of {id:?} sits on its own row");
        assert!(steps_left(key), "{key:?} steps the paddle left");
    }
}

#[test]
fn each_row_steers_right_with_its_own_key() {
    for id in ROWS {
        let key = steer_right(id);
        assert!(row_has(id, key), "the right key of {id:?} sits on its own row");
        assert!(steps_right(key), "{key:?} steps the paddle right");
    }
}

#[test]
fn a_round_of_the_top_row_never_asks_a_home_key() {
    let lesson = at(LessonId::TopRow);
    assert!(TOP_KEYS.contains(&lesson.asks()), "a top row round asks a top row key");
}

#[test]
fn a_round_of_the_bottom_row_never_asks_a_home_key() {
    let lesson = at(LessonId::Last);
    assert!(BOTTOM_KEYS.contains(&lesson.asks()), "a bottom row round asks a bottom row key");
}

#[test]
fn a_round_asks_the_key_that_steps_the_paddle_toward_the_ball() {
    for id in ROWS {
        let lesson = at(id);
        let want = if lesson.board.paddle < lesson.board.ball.column {
            steer_right(id)
        } else {
            steer_left(id)
        };
        assert_eq!(lesson.asks(), want, "the round of {id:?} asks the key that closes the gap");
    }
}

#[test]
fn the_first_key_of_a_row_steps_the_paddle_left() {
    for id in ROWS {
        let key = row_keys(id)[0];
        assert!(steps_left(key), "the first key of {id:?} steps the paddle left");
    }
}

#[test]
fn a_bottom_row_key_sits_left_of_the_paddle() {
    for key in [Key::Z, Key::X, Key::C, Key::V] {
        assert!(steps_left(key), "{key:?} steps the paddle left");
    }
}
