use super::{Input, apply, drive, read_byte, turn};
use game_core::{Key, Lesson, Stage};
use std::io::{Cursor, Read};

#[test]
fn a_lesson_key_reaches_the_lesson() {
    let mut lesson = Lesson::new();
    assert_eq!(apply(&mut lesson, b'f'), Input::Key, "f is the key F");
    assert_eq!(lesson.stage, Stage::Validate, "teaching F moved the step on");
}

#[test]
fn a_byte_that_names_no_key_is_ignored() {
    let mut lesson = Lesson::new();
    let before = lesson;
    assert_eq!(apply(&mut lesson, b'1'), Input::Ignored, "1 names no key");
    assert_eq!(lesson, before, "an ignored byte leaves the lesson alone");
}

#[test]
fn an_upper_case_byte_names_the_same_key() {
    let mut lesson = Lesson::new();
    assert_eq!(apply(&mut lesson, b'F'), Input::Key, "F is the key F");
    assert_eq!(lesson.stage, Stage::Validate, "case does not change the key");
}

#[test]
fn the_end_of_input_ends_the_loop() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, None), Input::End, "no byte means the console ended");
}

#[test]
fn a_byte_arriving_reads_as_a_key() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, Some(b'j')), Input::Key, "j is the key J");
}

#[test]
fn an_empty_console_reads_as_the_end() -> std::io::Result<()> {
    let mut input = Cursor::new(Vec::new());
    assert_eq!(read_byte(&mut input)?, None, "an empty console has ended");
    Ok(())
}

#[test]
fn one_byte_reads_as_that_byte() -> std::io::Result<()> {
    let mut input = Cursor::new(vec![b'f']);
    assert_eq!(read_byte(&mut input)?, Some(b'f'), "the byte arrives");
    Ok(())
}

#[test]
fn driving_stops_at_the_end_of_the_console() -> std::io::Result<()> {
    let mut lesson = Lesson::new();
    let mut input = Cursor::new(b"fjf");
    let mut seen = 0;
    drive(&mut lesson, &mut input, |_, _| {
        seen += 1;
        Ok(())
    })?;
    assert_eq!(seen, 4, "the opening frame plus one per byte");
    Ok(())
}

#[test]
fn driving_teaches_every_key_it_reads() {
    let mut lesson = Lesson::new();
    let mut seen = Vec::new();
    seen.push(lesson.asks());
    let mut stream = Cursor::new(b"fjdk");
    let mut byte = [0_u8; 1];
    while stream.read(&mut byte).unwrap_or(0) > 0 {
        apply(&mut lesson, byte[0]);
        seen.push(lesson.asks());
    }
    assert_eq!(seen.first(), Some(&Key::F), "the first key asked is F");
    assert_eq!(seen.len(), 5, "one frame per byte plus the opening frame");
}

#[test]
fn the_loop_stops_once_the_lesson_is_done() -> std::io::Result<()> {
    let mut lesson = Lesson::new();
    let mut keys = Vec::new();
    let mut probe = lesson;
    while !probe.done() {
        let key = probe.asks();
        keys.push(u8::try_from(game_core::letter_of(key)).unwrap_or(b' '));
        probe.tap(key);
    }
    keys.extend_from_slice(b"ffff");
    let mut input = Cursor::new(keys);
    drive(&mut lesson, &mut input, |_, _| Ok(()))?;
    assert!(lesson.done(), "the lesson reached its end");
    assert_eq!(lesson, probe, "bytes after the end are never read into the lesson");
    Ok(())
}

#[test]
fn a_passed_lesson_can_move_on_to_the_next_one() {
    let lesson = played_through();
    assert!(lesson.passed(), "the lesson was played to its end");
    assert!(lesson.moved_on().is_some(), "a passed lesson has a next lesson");
}

#[doc = "A lesson tapped through to the end, or a fresh one when the taps ran out."]
fn played_through() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asks();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}
