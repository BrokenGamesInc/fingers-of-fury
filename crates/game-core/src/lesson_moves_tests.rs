#![doc = "Tests for the lesson a player moves on to once this one has passed."]

use super::*;

#[doc = "A lesson every step has been scored."]
fn all_done() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < guard_for() {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

#[doc = "A generous tap count for a full run through the lesson."]
fn guard_for() -> usize {
    LAST * 20
}

#[test]
fn a_passed_lesson_names_the_lesson_after_it() {
    let lesson = all_done();
    assert!(lesson.passed(), "the walked lesson has passed");
    assert_eq!(lesson.next(), Some(LessonId::TopRow), "the top row follows the home row");
}

#[test]
fn moving_on_starts_the_next_lesson() {
    let lesson = all_done().moved_on().unwrap_or_default();
    assert_eq!(lesson.id, LessonId::TopRow, "moving on opens the top row lesson");
    assert_eq!(lesson.step, FIRST, "the next lesson opens on its first step");
    assert_eq!(lesson.stage, Stage::Teach, "the next lesson teaches its first key");
}

#[test]
fn moving_on_keeps_nothing_of_the_last_run() {
    let lesson = all_done().moved_on().unwrap_or_default();
    assert_eq!(lesson.taps, 0, "a new lesson starts with no drill taps");
    assert_eq!(lesson.run.correct, 0, "a new lesson scores nothing yet");
}

#[test]
fn a_lesson_not_passed_cannot_move_on() {
    assert_eq!(Lesson::new().moved_on(), None, "a fresh lesson has nothing to move on to");
}

#[test]
fn the_last_lesson_has_no_lesson_after_it() {
    let lesson = Lesson { id: LessonId::Last, ..all_done() };
    assert_eq!(lesson.moved_on(), None, "the last lesson ends the game");
}
