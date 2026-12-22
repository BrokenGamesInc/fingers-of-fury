use super::{Input, drive, turn};
use game_core::{Lesson, Stage};
use std::io::Cursor;

#[test]
fn a_quit_byte_ends_the_loop() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, Some(b'.')), Input::End, "a dot asks to quit");
    assert_eq!(turn(&mut lesson, Some(0x1b)), Input::End, "Escape asks to quit");
}

#[test]
fn a_letter_is_never_a_command() {
    for byte in b'a'..=b'z' {
        let mut lesson = Lesson::new();
        let outcome = turn(&mut lesson, Some(byte));
        assert!(matches!(outcome, Input::Key | Input::Ignored), "{byte} is a key, not a command");
        assert!(
            matches!(
                turn(&mut lesson, Some(byte.to_ascii_uppercase())),
                Input::Key | Input::Ignored
            ),
            "upper case too"
        );
    }
}

#[test]
fn a_control_byte_below_the_space_is_no_help() {
    let mut lesson = Lesson::new();
    assert_ne!(turn(&mut lesson, Some(0x1f)), Input::Help, "0x1f is not a question mark");
}

#[test]
fn the_control_byte_ends_the_loop() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, Some(b'\x03')), Input::End, "the control byte asks to quit");
}

#[test]
fn a_control_byte_stops_the_loop_early() -> std::io::Result<()> {
    let mut lesson = Lesson::new();
    let mut input = Cursor::new(b"fjf\x03fx");
    let mut seen = 0;
    drive(&mut lesson, &mut input, |_, _| {
        seen += 1;
        Ok(())
    })?;
    assert_eq!(seen, 4, "the opening frame, one per byte read, and nothing for the control");
    assert_ne!(lesson, Lesson::new(), "the control byte stops the loop where it was");
    Ok(())
}

#[test]
fn the_letters_r_and_x_are_keys_a_lesson_can_ask() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, Some(b'r')), Input::Key, "r reaches the lesson");
    assert_eq!(turn(&mut lesson, Some(b'X')), Input::Key, "X reaches the lesson");
}

#[test]
fn a_restart_byte_starts_the_lesson_again() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, Some(b'!')), Input::Restart, "! asks to restart");
}

#[test]
fn a_help_byte_asks_what_the_keys_do() {
    let mut lesson = Lesson::new();
    assert_eq!(turn(&mut lesson, Some(b'?')), Input::Help, "? asks for help");
}

#[test]
fn a_restart_starts_a_fresh_lesson() -> std::io::Result<()> {
    let mut lesson = Lesson::new();
    let mut input = Cursor::new(b"fff");
    drive(&mut lesson, &mut input, |_, _| Ok(()))?;
    assert_ne!(lesson, Lesson::new(), "the lesson moved on before the restart");
    let mut after = Cursor::new(b"!");
    drive(&mut lesson, &mut after, |_, _| Ok(()))?;
    assert_eq!(lesson, Lesson::new(), "the restart put the lesson back to the start");
    Ok(())
}

#[test]
fn a_help_byte_shows_help_and_the_loop_goes_on() -> std::io::Result<()> {
    let mut lesson = Lesson::new();
    let mut input = Cursor::new(b"f?f");
    let mut seen = Vec::new();
    drive(&mut lesson, &mut input, |asked, _| {
        seen.push(asked);
        Ok(())
    })?;
    assert_eq!(seen.len(), 4, "the opening frame, a tap, the help lines, and the next tap");
    assert_eq!(seen.get(2), Some(&Input::Help), "the help lines are asked for");
    assert_eq!(lesson.stage, Stage::Check, "the tap after the help still reached the lesson");
    Ok(())
}

#[test]
fn a_quit_byte_stops_the_loop_early() -> std::io::Result<()> {
    let mut lesson = Lesson::new();
    let mut input = Cursor::new(b"fjf..");
    let mut seen = 0;
    drive(&mut lesson, &mut input, |_, _| {
        seen += 1;
        Ok(())
    })?;
    assert_eq!(seen, 4, "the opening frame, one per byte read, and nothing for the quit");
    Ok(())
}
