#![doc = "Tests for the word catch that a lesson's last step plays."]

use super::*;

#[doc = "How many taps a lesson needs to reach its catch."]
fn to_catch() -> usize {
    200
}

#[doc = "How many taps a full catch allows."]
fn reach() -> usize {
    rows()
}

#[doc = "A lesson walked on until its catch is open."]
fn caught_up() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.catch_open() && guard < to_catch() {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

#[test]
fn the_last_step_of_a_lesson_opens_its_catch() {
    let lesson = caught_up();
    assert_eq!(lesson.step, steps_of(LessonId::HomeKeys), "the catch opens on the last step");
    assert!(lesson.catch_open(), "the last step plays the catch");
}

#[test]
fn a_step_before_the_last_one_does_not_open_its_catch() {
    let lesson = Lesson { step: FIRST, ..Lesson::new() };
    assert!(!lesson.catch_open(), "an earlier step plays the round instead");
}

#[test]
fn the_catch_asks_a_letter_the_lesson_teaches() {
    let lesson = caught_up();
    let want = words()[0].asks_at(0).unwrap_or(Key::F);
    assert!(lesson.learns(want), "the catch asks a key the lesson teaches");
}

#[test]
fn the_catch_holds_the_last_step_while_it_runs() {
    let lesson = caught_up();
    assert_eq!(lesson.step, steps_of(LessonId::HomeKeys), "the catch holds the last step");
    assert!(lesson.done() || lesson.catch_open(), "the lesson stays on its catch");
}

#[test]
fn a_wrong_letter_in_the_catch_holds_the_step() {
    let mut lesson = caught_up();
    let before = lesson.step;
    lesson.tap(Key::Z);
    assert_eq!(lesson.step, before, "a miss does not close the step");
    assert!(!lesson.done(), "a miss leaves the catch open");
}

#[test]
fn the_lesson_passes_when_its_catch_is_caught() {
    let mut lesson = caught_up();
    let mut guard = 0;
    while !lesson.done() && guard < reach() {
        let key = lesson.catch.asks();
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.passed(), "a lesson whose catch is caught is passed");
}

#[test]
fn a_lesson_whose_catch_misses_every_letter_is_not_passed() {
    let mut lesson = caught_up();
    let mut guard = 0;
    while !lesson.done() && guard < reach() {
        lesson.tap(Key::Z);
        guard += 1;
    }
    assert!(!lesson.passed(), "a lesson of misses is not passed");
}
