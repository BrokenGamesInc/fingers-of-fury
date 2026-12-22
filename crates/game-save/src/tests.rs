use super::{Progress, decode, encode, read, write};
use crate::file::side_of;
use game_core::LessonId;
use std::fs;
use std::path::PathBuf;

#[doc = "A path under the target directory, unique to one test."]
fn named(tag: &str) -> PathBuf {
    PathBuf::from("target").join("game-save-tests").join(tag)
}

#[test]
fn a_saved_progress_reads_back_the_same() {
    let path = named("round-trip.txt");
    let want = Progress { found: true, lesson: LessonId::TopRow, score: 42 };
    assert!(write(&path, want).is_ok(), "the save is written");
    assert_eq!(read(&path).unwrap_or_default(), want, "a save round trips");
}

#[test]
fn a_missing_save_does_not_read() {
    let path = named("missing.txt");
    fs::remove_file(&path).ok();
    assert!(read(&path).is_err(), "no file reads as an error");
}

#[test]
fn a_save_names_its_lesson_and_score() {
    let text = encode(Progress { found: true, lesson: LessonId::Last, score: 7 });
    assert_eq!(text, "Last 7", "a save holds its lesson and score");
}

#[test]
fn a_text_that_is_not_a_save_reads_as_the_first_lesson() {
    assert_eq!(decode("nonsense").lesson, LessonId::HomeKeys, "a junk save starts over");
    assert_eq!(decode("nonsense").score, 0, "a junk save holds no score");
}

#[test]
fn a_partial_save_keeps_the_part_it_holds() {
    assert_eq!(decode("TopRow").score, 0, "a save with no score scores nothing");
    assert_eq!(decode("TopRow 9").lesson, LessonId::TopRow, "a save with a score keeps its lesson");
}

#[test]
fn a_better_score_lifts_the_save_and_a_lower_one_does_not() {
    assert_eq!(Progress::default().better(5), 5, "a later score lifts the save");
    let held = Progress { score: 9, ..Progress::default() };
    assert_eq!(held.better(2), 9, "a lower score does not");
}

#[test]
fn passing_a_lesson_continues_on_the_next_one() {
    let saved = Progress::default().kept(LessonId::HomeKeys, 30);
    assert_eq!(saved.lesson, LessonId::TopRow, "the save moves on to the lesson that follows");
    assert!(saved.found, "a kept save counts as found");
    assert_eq!(saved.score, 30, "the score is kept");
}

#[test]
fn passing_the_last_lesson_stays_on_it() {
    let saved = Progress::default().kept(LessonId::Last, 5);
    assert_eq!(saved.lesson, LessonId::Last, "nothing follows the last lesson");
}

#[test]
fn replaying_an_earlier_lesson_never_moves_the_save_back() {
    let held = Progress { found: true, lesson: LessonId::Last, score: 50 };
    let saved = held.kept(LessonId::HomeKeys, 10);
    assert_eq!(saved.lesson, LessonId::Last, "the save keeps the furthest lesson");
    assert_eq!(saved.score, 50, "a lower score does not replace the best");
}

#[test]
fn a_write_cut_short_leaves_the_old_save_whole() {
    let path = named("cut-short.txt");
    let old = Progress { found: true, lesson: LessonId::TopRow, score: 12 };
    assert!(write(&path, old).is_ok(), "the first save is written");
    fs::write(side_of(&path), "To").ok();
    assert_eq!(read(&path).unwrap_or_default(), old, "a half written side file is never read");
}

#[test]
fn a_write_after_a_cut_short_one_replaces_the_save() {
    let path = named("after-cut.txt");
    fs::create_dir_all(named("")).ok();
    fs::write(side_of(&path), "junk").ok();
    let want = Progress { found: true, lesson: LessonId::Last, score: 3 };
    assert!(write(&path, want).is_ok(), "the save is written over a stale side file");
    assert_eq!(read(&path).unwrap_or_default(), want, "the new save is the one read");
    assert!(!side_of(&path).exists(), "the side file is gone once it replaced the save");
}
