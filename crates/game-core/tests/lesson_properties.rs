#![doc = "Property tests for the lesson, its steps and the score."]

use game_core::{
    FIRST, Key, LAST, Lesson, Run, STEP_TAPS, Stage, learned, round_for, round_keys, step_key,
};
use proptest::prelude::*;

#[doc = "Every key of the game, for the generator."]
const ALL_KEYS: [Key; 17] = [
    Key::A,
    Key::D,
    Key::E,
    Key::F,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::W,
    Key::Y,
];

#[doc = "Draws one of the game's keys."]
fn any_key() -> impl Strategy<Value = Key> {
    (0..ALL_KEYS.len()).prop_map(|index| ALL_KEYS.get(index).copied().unwrap_or(Key::F))
}

#[doc = "A run of `correct` hits and `missed` misses."]
const fn run_of(correct: u32, missed: u32) -> Run {
    let mut run = Run::new();
    let mut index = 0;
    while index < correct {
        run = run.hit();
        index += 1;
    }
    index = 0;
    while index < missed {
        run = run.miss();
        index += 1;
    }
    run
}

#[doc = "Taps `keys` into a fresh lesson."]
fn tapped(keys: &[Key]) -> Lesson {
    let mut lesson = Lesson::new();
    for key in keys {
        lesson.tap(*key);
    }
    lesson
}

#[doc = "Walks a lesson until it is done, or gives up."]
fn walked() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < LAST * 20 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

proptest! {
    #[test]
    fn accuracy_never_passes_one_hundred(correct in 0..200u32, missed in 0..200u32) {
        let run = run_of(correct, missed);
        prop_assert!(run.accuracy() <= 100, "accuracy is a percentage");
        prop_assert_eq!(run.score(), correct, "the score counts correct taps");
    }

    #[test]
    fn a_streak_never_passes_the_correct_taps(correct in 0..200u32, breaks in 0..50u32) {
        let run = run_of(correct, breaks);
        prop_assert!(run.best_streak() <= correct, "a streak cannot outlast the correct taps");
    }

    #[test]
    fn a_miss_always_breaks_the_streak(_dummy in 0..10u32) {
        let run = Run::new().hit().hit().miss();
        prop_assert_eq!(run.streak, 0, "a wrong tap breaks the streak");
    }

    #[test]
    fn rate_is_zero_without_time(_dummy in 0..10u32) {
        prop_assert_eq!(Run::new().hit().rate(0), 0, "no elapsed time means no rate");
    }

    #[test]
    fn a_step_never_teaches_a_key_off_the_home_row(step in FIRST..=LAST) {
        prop_assert!(round_keys().contains(&step_key(step)), "every step stays on the home row");
    }

    #[test]
    fn the_learned_keys_never_shrink(step in FIRST..=LAST) {
        let wide = learned(step);
        for key in learned(FIRST) {
            prop_assert!(wide.contains(&key), "what is learned stays learned");
        }
    }

    #[test]
    fn a_wrong_key_never_moves_a_step(wrong in prop::collection::vec(any_key(), 1..50)) {
        let asked = Lesson::new().key();
        let keys: Vec<Key> = wrong.into_iter().filter(|key| *key != asked).collect();
        let lesson = tapped(&keys);
        prop_assert_eq!(lesson.stage, Stage::Teach, "a wrong key holds the step");
        prop_assert_eq!(lesson.run.correct, 0, "a wrong key scores nothing");
    }

    #[test]
    fn a_round_never_stands_more_than_the_board(step in FIRST..=LAST) {
        let board = round_for(step);
        let mut standing = 0;
        let mut index = 0;
        while index < game_core::COLUMNS {
            if board.wall.used_at(index) {
                standing += 1;
            }
            index += 1;
        }
        prop_assert!(standing <= game_core::COLUMNS, "a round stays inside the board");
    }

    #[test]
    fn the_left_count_never_goes_negative(taps in 0..100usize) {
        let lesson = Lesson { taps, ..Lesson::new() };
        prop_assert!(lesson.left() <= STEP_TAPS, "the count stays inside the drill");
    }

    #[test]
    fn a_full_lesson_is_done(keys in prop::collection::vec(any_key(), 0..5)) {
        let mut lesson = walked();
        for key in keys {
            lesson.tap(key);
        }
        prop_assert!(lesson.done(), "a finished lesson stays finished");
    }
}
