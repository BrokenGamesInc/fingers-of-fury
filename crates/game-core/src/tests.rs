use super::*;

#[test]
fn new_player_starts_first_lesson() {
    let player = Player::new();
    assert_eq!(player.first_lesson(), Lesson::HomeKeys, "a new player starts with home keys");
}

#[test]
fn progress_starts_on_home_drill() {
    let progress = Progress::new();
    assert_eq!(progress.lesson, Lesson::HomeKeys, "lesson is home keys");
    assert_eq!(progress.stage, Stage::Drill, "stage is drill");
    assert_eq!(progress.taps, 0, "taps start at zero");
    assert_eq!(progress.expected, Some(Key::F), "first key is F");
}

#[test]
fn correct_key_advances_taps() {
    let progress = Progress::new();
    let after = next(&progress, Key::F);
    assert_eq!(after.taps, 1, "one correct tap counted");
    assert_eq!(after.expected, Some(Key::J), "next expected key is J");
}

#[test]
fn wrong_key_does_not_count() {
    let progress = Progress::new();
    let after = next(&progress, Key::J);
    assert_eq!(after.taps, 0, "wrong key adds no tap");
    assert_eq!(after.expected, Some(Key::F), "still expects F");
}

#[test]
fn drill_passes_at_twenty_then_enters_paddle() {
    let mut progress = Progress::new();
    for _ in 0..20 {
        progress = next(&progress, progress.expected.unwrap_or(Key::F));
    }
    assert_eq!(progress.stage, Stage::Paddle, "drill passed moves to paddle");
    assert_eq!(progress.taps, 0, "paddle resets the tap counter");
    assert_eq!(progress.expected, Some(Key::F), "paddle starts on F");
}

#[test]
fn paddle_completes_after_twenty_taps() {
    let mut progress = Progress::new();
    for _ in 0..20 {
        progress = next(&progress, progress.expected.unwrap_or(Key::F));
    }
    for _ in 0..20 {
        progress = next(&progress, progress.expected.unwrap_or(Key::F));
    }
    assert!(progress.is_complete(), "paddle taps complete the slice");
}

#[test]
fn advance_lesson_stops_when_complete() {
    let mut progress = Progress::new();
    for _ in 0..40 {
        progress = next(&progress, progress.expected.unwrap_or(Key::F));
    }
    assert_eq!(advance_lesson(&progress), None, "no further lesson once complete");
}

#[test]
fn incomplete_states_are_not_complete() {
    assert!(!Progress::new().is_complete(), "fresh progress is not complete");

    let mut drill = Progress::new();
    for _ in 0..19 {
        drill = next(&drill, drill.expected.unwrap_or(Key::F));
    }
    assert!(!drill.is_complete(), "mid-drill is not complete");

    let mut progress = Progress::new();
    for _ in 0..20 {
        progress = next(&progress, progress.expected.unwrap_or(Key::F));
    }
    for _ in 0..19 {
        progress = next(&progress, progress.expected.unwrap_or(Key::F));
    }
    assert!(!progress.is_complete(), "paddle under 20 taps is not complete");
}

#[test]
fn advance_lesson_returns_progress_while_incomplete() {
    let progress = Progress::new();
    assert_eq!(advance_lesson(&progress), Some(progress), "lesson continues while incomplete");

    let mut drill = Progress::new();
    for _ in 0..10 {
        drill = next(&drill, drill.expected.unwrap_or(Key::F));
    }
    assert_eq!(advance_lesson(&drill), Some(drill), "mid-lesson still advances");
}
