#![doc = "Tests for the progress a player's run saves."]

use crate::save::{Progress, decode, encode};
use game_core::LessonId;

#[test]
fn a_progress_saves_as_its_lesson_and_score() {
    let held = Progress { found: true, lesson: LessonId::TopRow, score: 7 };
    assert_eq!(encode(held), "TopRow 7", "a progress saves its lesson and score");
}

#[test]
fn a_saved_text_reads_back_as_the_progress_it_held() {
    let held = Progress { found: true, lesson: LessonId::Last, score: 12 };
    assert_eq!(decode(&encode(held)), held, "a save reads back as it was written");
}

#[test]
fn an_unknown_name_reads_as_the_first_lesson() {
    let held = decode("Nothing 4");
    assert_eq!(held.lesson, LessonId::HomeKeys, "an unknown name reads as the first lesson");
}

#[test]
fn a_score_that_is_not_a_number_reads_as_none() {
    let held = decode("HomeKeys lots");
    assert_eq!(held.score, 0, "a broken score reads as none");
}

#[test]
fn a_better_score_keeps_the_higher_one() {
    let held = Progress { found: true, lesson: LessonId::HomeKeys, score: 3 };
    assert_eq!(held.better(9), 9, "a better score is kept");
    assert_eq!(held.better(1), 3, "a lower score is left alone");
}

#[test]
fn a_read_save_says_a_file_was_found() {
    let held = decode("HomeKeys 5");
    assert!(held.found, "a save read from the disk says a file was found");
}

#[test]
fn a_fresh_progress_says_no_file_was_found() {
    let held = Progress::default();
    assert!(!held.found, "a fresh progress says no file was found");
}
