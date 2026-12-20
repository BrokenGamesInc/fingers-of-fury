#![doc = "Tests for the save file of a player's progress."]

use super::save::*;
use game_core::LessonId;
use std::path::PathBuf;

#[doc = "A path under the target directory, unique to one test."]
fn named(tag: &str) -> PathBuf {
    PathBuf::from("target").join("save").join(tag)
}

#[test]
fn a_saved_progress_reads_back_the_same() {
    let path = named("round-trip.txt");
    let want = Progress { lesson: LessonId::TopRow, score: 42 };
    write(path.as_path(), want).ok();
    assert_eq!(read(path.as_path()).unwrap_or_default(), want, "a save round trips");
}

#[test]
fn a_missing_save_reads_as_a_fresh_progress() {
    let path = named("missing-save.txt");
    fs_remove(path.as_path());
    assert_eq!(
        read(path.as_path()).unwrap_or_default(),
        Progress::default(),
        "no save means no progress"
    );
}

#[test]
fn a_save_names_its_lesson_and_score() {
    let text = encode(Progress { lesson: LessonId::Last, score: 7 });
    assert_eq!(text, "Last 7", "a save holds its lesson and score");
}

#[test]
fn a_text_that_is_not_a_save_reads_as_a_fresh_progress() {
    assert_eq!(decode("nonsense"), Progress::default(), "a junk save reads as no progress");
}

#[test]
fn a_partial_save_keeps_the_part_it_holds() {
    assert_eq!(decode("TopRow").score, 0, "a save with no score scores nothing");
    assert_eq!(decode("TopRow 9").lesson, LessonId::TopRow, "a save with a score keeps its lesson");
}

#[test]
fn a_new_progress_has_no_score_yet() {
    assert_eq!(Progress::default().score, 0, "a fresh player has scored nothing");
    assert_eq!(Progress::default().better(5), 5, "a later score lifts the save");
    assert_eq!(
        Progress { lesson: LessonId::Last, score: 9 }.better(2),
        9,
        "a lower score does not"
    );
}

#[doc = "Removes a save file so a test can read it as missing."]
fn fs_remove(path: &std::path::Path) {
    std::fs::remove_file(path).ok();
}
