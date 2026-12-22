#![doc = "Tests for the lines a report draws and the names the frame carries."]

use super::game::*;
use game_core::{Lesson, Stage};

#[doc = "A fresh lesson."]
const fn fresh() -> Lesson {
    Lesson::new()
}

#[doc = "The frame one lesson draws as."]
#[must_use]
fn frame(lesson: &Lesson) -> Frame {
    draw(lesson)
}

#[doc = "The text the shell writes for one lesson."]
fn drawn(lesson: &Lesson) -> String {
    let mut out = Vec::new();
    report(&mut out, &frame(lesson)).expect("writing to a buffer cannot fail");
    String::from_utf8(out).expect("the frame is ASCII")
}

#[test]
fn a_frame_carries_the_score() {
    assert_eq!(frame(&fresh()).accuracy, 0, "a fresh lesson has no accuracy");
}

#[test]
fn a_frame_names_the_finger() {
    assert_eq!(
        frame(&fresh()).finger,
        "LeftIndex",
        "the first step is reached with the left index"
    );
}

#[test]
fn a_done_lesson_draws_done() {
    assert_eq!(
        frame(&Lesson { stage: Stage::Done, ..Lesson::new() }).stage,
        "done",
        "a closed lesson says so"
    );
}

#[test]
fn a_report_line_names_the_key() {
    assert!(drawn(&fresh()).contains('f'), "the report names the key to tap");
}

#[test]
fn a_report_line_names_the_score() {
    assert!(drawn(&fresh()).contains("score"), "the report shows the score");
}

#[test]
fn a_report_line_names_the_step() {
    assert!(drawn(&fresh()).contains("step"), "the report shows which step is taught");
}

#[test]
fn a_report_line_names_the_finger() {
    assert!(drawn(&fresh()).contains("LeftIndex"), "the report names the finger");
}

#[test]
fn a_report_line_names_the_finger_of_the_key_it_asks() {
    let line = drawn(&fresh());
    assert!(line.contains("tap f (LeftIndex)"), "the report names the key and its finger");
}

#[test]
fn a_round_of_the_top_row_names_a_top_row_finger() {
    let lesson = Lesson { id: game_core::LessonId::TopRow, ..Lesson::new() };
    assert!(
        drawn(&lesson).contains("tap r (LeftIndex)"),
        "the R key of the top row is an index key"
    );
}

#[test]
fn a_done_report_shows_the_score() {
    let lesson = Lesson { stage: Stage::Done, ..Lesson::new() };
    assert!(drawn(&lesson).contains("lesson passed"), "a passed lesson says so");
}
