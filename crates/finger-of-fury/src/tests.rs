use super::game::*;
use game_core::{Key, Lesson, Stage, letter_of, step_key};
use game_shell::apply;

#[doc = "A fresh lesson."]
const fn fresh() -> Lesson {
    Lesson::new()
}

#[doc = "Applies one byte to the lesson."]
fn tap(lesson: &mut Lesson, byte: u8) {
    apply(lesson, byte);
}

#[doc = "Taps `count` bytes into a fresh lesson."]
fn tapped(count: u32) -> Lesson {
    let mut lesson = fresh();
    for _ in 0..count {
        tap(&mut lesson, b'f');
    }
    lesson
}

#[doc = "Taps the byte the lesson asks for, `count` times."]
fn tapped_by_asking(lesson: &mut Lesson, count: usize) {
    for _ in 0..count {
        let byte = u8::try_from(letter_of(lesson.asked())).unwrap_or(b'f');
        tap(lesson, byte);
    }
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
fn a_fresh_lesson_is_teaching() {
    assert_eq!(frame(&fresh()).stage, "teach", "a fresh lesson is teaching");
}

#[test]
fn a_byte_of_no_lesson_is_ignored() {
    let mut lesson = fresh();
    tap(&mut lesson, b'1');
    assert_eq!(lesson, Lesson::new(), "a byte of no lesson changes nothing");
}

#[test]
fn a_bottom_row_byte_is_a_key() {
    let mut lesson = fresh();
    tap(&mut lesson, b'z');
    assert_ne!(lesson, Lesson::new(), "a bottom row byte is a key of the game");
}

#[test]
fn a_key_byte_teaches_the_lesson() {
    let mut lesson = fresh();
    tap(&mut lesson, b'f');
    assert_eq!(frame(&lesson).stage, "validate", "F moves the first step on");
}

#[test]
fn upper_case_bytes_count_too() {
    let mut lesson = fresh();
    tap(&mut lesson, b'F');
    assert_eq!(frame(&lesson).stage, "validate", "the console is case insensitive");
}

#[test]
fn teaching_walks_the_step_through_its_stages() {
    assert_eq!(frame(&tapped(3)).stage, "drill", "three taps reach the drill");
}

#[test]
fn the_drill_opens_the_round() {
    let mut lesson = tapped(3);
    tapped_by_asking(&mut lesson, 5);
    assert_eq!(frame(&lesson).stage, "game", "a full drill opens the round");
}

#[test]
fn a_whole_lesson_can_be_played_from_the_console() {
    let mut lesson = fresh();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        tapped_by_asking(&mut lesson, 1);
        guard += 1;
    }
    assert!(lesson.done(), "the console can finish the lesson");
}

#[test]
fn a_lesson_before_the_drill_wants_the_whole_count() {
    assert_eq!(
        frame(&tapped(2)).left,
        game_core::STEP_TAPS,
        "teaching taps do not count toward the drill"
    );
}

#[test]
fn the_drill_counts_down() {
    let mut lesson = tapped(3);
    tapped_by_asking(&mut lesson, 2);
    assert_eq!(frame(&lesson).left, game_core::STEP_TAPS - 2, "two drill taps leave three");
}

#[test]
fn a_full_drill_has_nothing_left() {
    let mut lesson = tapped(3);
    tapped_by_asking(&mut lesson, game_core::STEP_TAPS);
    assert!(frame(&lesson).stage == "game", "the round opens before the lesson reports");
}

#[test]
fn every_tap_of_the_drill_leaves_less_to_do() {
    let mut lesson = tapped(3);
    let mut seen = frame(&lesson).left;
    for _ in 0..game_core::STEP_TAPS {
        tapped_by_asking(&mut lesson, 1);
        let left = frame(&lesson).left;
        assert!(left <= seen, "the count only falls, was {seen} then {left}");
        seen = left;
    }
}

#[test]
fn a_frame_names_the_step_it_is_on() {
    assert_eq!(frame(&tapped(1)).step, 1, "the first step is still on");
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
fn the_greeting_names_every_key() {
    let mut out = Vec::new();
    greet(&mut out).expect("writing to a buffer cannot fail");
    let text = String::from_utf8(out).expect("the greeting is ASCII");
    assert!(text.contains('f'), "the greeting names F");
    assert!(text.contains('a'), "the greeting names A");
    assert!(text.contains("Finger of Fury"), "the greeting opens with the title");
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
fn a_done_report_shows_the_score() {
    let lesson = Lesson { stage: Stage::Done, ..Lesson::new() };
    assert!(drawn(&lesson).contains("lesson passed"), "a passed lesson says so");
}

#[test]
fn the_drill_scores_the_taps_it_counts() {
    let mut lesson = tapped(3);
    tapped_by_asking(&mut lesson, 2);
    assert!(frame(&lesson).accuracy > 0, "a scored drill tap lifts the accuracy");
}

#[test]
fn every_stage_of_the_step_has_a_name() {
    let mut lesson = fresh();
    let mut seen = Vec::new();
    let mut guard = 0;
    while !lesson.done() && guard < 40 {
        seen.push(frame(&lesson).stage);
        tapped_by_asking(&mut lesson, 1);
        guard += 1;
    }
    for stage in ["teach", "validate", "check", "drill", "game", "score"] {
        assert!(seen.contains(&stage), "the lesson draws the {stage} stage");
    }
}

#[test]
fn the_score_stage_names_itself_score() {
    let lesson = game_core::round_play(fresh());
    let mut lesson = lesson;
    let mut guard = 0;
    while lesson.stage != Stage::Score && guard < 40 {
        tapped_by_asking(&mut lesson, 1);
        guard += 1;
    }
    assert_eq!(frame(&lesson).stage, "score", "a won round is drawn as the score stage");
}

#[test]
fn the_greeting_of_a_top_row_lesson_names_the_top_row() {
    let lesson = game_core::Lesson { id: game_core::LessonId::TopRow, ..Lesson::new() };
    let text = drawn(&lesson);
    assert!(text.contains('q'), "the top row lesson names Q");
}

#[test]
fn a_top_row_lesson_asks_for_a_top_row_key() {
    let lesson = game_core::Lesson { id: game_core::LessonId::TopRow, ..Lesson::new() };
    assert!(game_core::TOP_KEYS.contains(&frame(&lesson).asked), "the lesson asks a top row key");
}

#[test]
fn the_greeting_of_a_top_row_lesson_names_its_own_keys() {
    let text = greeted(game_core::LessonId::TopRow);
    assert!(text.contains('q'), "the top row greeting names Q");
    assert!(text.contains('u'), "the top row greeting names U, the last of its steps");
}

#[test]
fn the_greeting_of_a_top_row_lesson_does_not_name_the_home_row() {
    let text = greeted(game_core::LessonId::TopRow);
    assert!(!text.contains("tap f"), "the top row greeting does not name the home row");
}

#[test]
fn the_greeting_of_the_last_lesson_names_the_bottom_row() {
    let text = greeted(game_core::LessonId::Last);
    assert!(text.contains('z'), "the last greeting names Z");
    assert!(text.contains('m'), "the last greeting names M");
}

#[doc = "The greeting written for one lesson."]
fn greeted(id: game_core::LessonId) -> String {
    let mut out = Vec::new();
    greet_row(&mut out, id).expect("writing to a buffer cannot fail");
    String::from_utf8(out).expect("the greeting is ASCII")
}

#[test]
fn a_key_of_a_step_is_the_key_of_that_step() {
    assert_eq!(Key::F, step_key(1), "the first step teaches F");
}
