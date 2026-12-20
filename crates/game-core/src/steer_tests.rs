#![doc = "Tests for the keys a lesson's own round steers the paddle with."]

use super::*;
use crate::fresh::fresh;
use crate::round::round_for;

#[doc = "The lesson on one row, with its round open on its first step."]
const fn at(id: LessonId) -> Lesson {
    let lesson = fresh(id);
    Lesson { stage: Stage::Game, board: round_for(FIRST), ..lesson }
}

#[test]
fn each_row_stears_with_its_own_left_key() {
    assert_eq!(steer_left(LessonId::HomeKeys), Key::F, "the home row steers left with F");
    assert_eq!(steer_left(LessonId::TopRow), Key::T, "the top row steers left with T");
    assert_eq!(steer_left(LessonId::Last), Key::B, "the bottom row steers left with B");
}

#[test]
fn each_row_stears_with_its_own_right_key() {
    assert_eq!(steer_right(LessonId::HomeKeys), Key::J, "the home row steers right with J");
    assert_eq!(steer_right(LessonId::TopRow), Key::Y, "the top row steers right with Y");
    assert_eq!(steer_right(LessonId::Last), Key::N, "the bottom row steers right with N");
}

#[test]
fn a_steering_key_sits_on_the_row_that_asks_for_it() {
    for id in [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last] {
        assert!(row_has(id, steer_left(id)), "the left key of {id:?} sits on its own row");
        assert!(row_has(id, steer_right(id)), "the right key of {id:?} sits on its own row");
    }
}

#[test]
fn a_round_of_the_top_row_never_asks_a_home_key() {
    let lesson = at(LessonId::TopRow);
    assert!(TOP_KEYS.contains(&lesson.asked()), "a top row round asks a top row key");
}

#[test]
fn a_round_of_the_bottom_row_never_asks_a_home_key() {
    let lesson = at(LessonId::Last);
    assert!(BOTTOM_KEYS.contains(&lesson.asked()), "a bottom row round asks a bottom row key");
}

#[test]
fn a_round_asks_the_key_that_steps_the_paddle_toward_the_ball() {
    for id in [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last] {
        let lesson = at(id);
        let want = if lesson.board.paddle < lesson.board.ball.column {
            steer_right(id)
        } else {
            steer_left(id)
        };
        assert_eq!(lesson.asked(), want, "the round of {id:?} asks the key that closes the gap");
    }
}

#[test]
fn a_bottom_row_key_sits_left_of_the_paddle() {
    for key in [Key::Z, Key::X, Key::C, Key::V, Key::B] {
        assert!(left_of_home(key), "{key:?} steps the paddle left");
    }
}
