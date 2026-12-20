#![doc = "Tests for the greeting each lesson opens with."]

use super::game::*;
use game_core::{Lesson, LessonId};

#[doc = "The greeting written for one lesson."]
fn greeted(id: LessonId) -> String {
    let mut out = Vec::new();
    greet_row(&mut out, id).expect("writing to a buffer cannot fail");
    String::from_utf8(out).expect("the greeting is ASCII")
}

#[test]
fn the_greeting_names_every_key() {
    let mut out = Vec::new();
    greet(&mut out).expect("writing to a buffer cannot fail");
    let text = String::from_utf8(out).expect("the greeting is ASCII");
    assert!(text.contains('f'), "the greeting names F");
    assert!(text.contains('a'), "the greeting names A");
    assert!(text.contains("Finger of Fury"), "the greeting opens with the title");
}

#[test]
fn the_greeting_of_a_top_row_lesson_names_its_own_keys() {
    let text = greeted(LessonId::TopRow);
    assert!(text.contains('q'), "the top row greeting names Q");
    assert!(text.contains('p'), "the top row greeting names P, the last of its steps");
}

#[test]
fn the_greeting_of_a_top_row_lesson_does_not_name_the_home_row() {
    let text = greeted(LessonId::TopRow);
    assert!(!text.contains("tap f"), "the top row greeting does not name the home row");
}

#[test]
fn the_greeting_of_the_last_lesson_names_the_bottom_row() {
    let text = greeted(LessonId::Last);
    assert!(text.contains('z'), "the last greeting names Z");
    assert!(text.contains('m'), "the last greeting names M");
}

#[test]
fn a_top_row_lesson_asks_for_a_top_row_key() {
    let lesson = Lesson { id: LessonId::TopRow, ..Lesson::new() };
    let mut out = Vec::new();
    report(&mut out, &draw(&lesson)).expect("writing to a buffer cannot fail");
    let text = String::from_utf8(out).expect("the frame is ASCII");
    assert!(
        game_core::TOP_KEYS
            .iter()
            .any(|key| text.contains(&game_core::letter_of(*key).to_lowercase().to_string())),
        "the lesson asks a top row key"
    );
}
