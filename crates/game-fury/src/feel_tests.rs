#![doc = "Tests for what one tap shows: the wall that breaks, the flash, the cheer and the combo."]

use crate::cheer::{cheer_of, combo_of};
use crate::colours::{ACCENT, BAD};
use crate::drill::{cleared_of, stood_of, warming};
use crate::flash::{frame_of, sparks_of};
use crate::shapes::cells_of;
use crate::tap::{Tap, tap_of};
use game_core::{LessonId, Run, Stage, on};

#[doc = "A lesson on one stage, with some taps counted."]
fn lesson_at(stage: Stage, taps: usize) -> game_core::Lesson {
    let mut lesson = on(LessonId::HomeKeys);
    lesson.stage = stage;
    lesson.taps = taps;
    lesson
}

#[doc = "A lesson whose run holds one streak."]
fn streaking(streak: u32) -> game_core::Lesson {
    let mut lesson = on(LessonId::HomeKeys);
    lesson.run = Run { streak, ..Run::default() };
    lesson
}

#[doc = "Whether two colours are the same colour."]
fn same(first: [f32; 4], second: [f32; 4]) -> bool {
    first.iter().zip(second).all(|(one, other)| one.to_bits() == other.to_bits())
}

#[test]
fn a_tap_that_changes_nothing_is_quiet() {
    assert_eq!(tap_of(Run::default(), Run::default()), Tap::Quiet, "no change, no tap");
}

#[test]
fn a_new_miss_is_a_miss() {
    let after = Run::default().miss();
    assert_eq!(tap_of(Run::default(), after), Tap::Miss, "a miss rose");
}

#[test]
fn a_new_hit_is_a_hit() {
    let after = Run::default().hit();
    assert_eq!(tap_of(Run::default(), after), Tap::Hit, "a hit rose");
}

#[test]
fn the_wall_stands_whole_before_the_first_tap() {
    assert_eq!(cleared_of(&lesson_at(Stage::Teach, 0)), 0, "nothing is broken yet");
    assert!(stood_of(&lesson_at(Stage::Teach, 0)).iter().all(|up| *up), "every column stands");
}

#[test]
fn each_step_of_the_drill_breaks_one_more_column() {
    let stages = [(Stage::Validate, 0), (Stage::Check, 0), (Stage::Verify, 0), (Stage::Verify, 1)];
    let gone: Vec<usize> =
        stages.iter().map(|(stage, taps)| cleared_of(&lesson_at(*stage, *taps))).collect();
    assert_eq!(gone, [1, 2, 3, 4], "one more column after every correct tap");
}

#[test]
fn the_wall_never_breaks_past_its_last_column() {
    assert!(cleared_of(&lesson_at(Stage::Verify, 9)) < 7, "one column always stands");
}

#[test]
fn the_wall_breaks_from_the_left() {
    let stood = stood_of(&lesson_at(Stage::Check, 0));
    assert_eq!(stood, [false, false, true, true, true, true, true], "the left two are gone");
}

#[test]
fn only_the_stages_before_the_round_warm_up() {
    for stage in [Stage::Teach, Stage::Validate, Stage::Check, Stage::Verify] {
        assert!(warming(&lesson_at(stage, 0)), "{stage:?} warms up");
    }
    for stage in [Stage::Game, Stage::Score, Stage::Done] {
        assert!(!warming(&lesson_at(stage, 0)), "{stage:?} does not");
    }
}

#[test]
fn a_quiet_tap_flashes_nothing() {
    assert!(frame_of(Tap::Quiet).is_empty(), "no frame");
    assert!(sparks_of(&lesson_at(Stage::Check, 0), Tap::Quiet).is_empty(), "no sparks");
}

#[test]
fn a_miss_flashes_a_red_frame_and_a_hit_a_gold_one() {
    assert!(frame_of(Tap::Miss).iter().all(|spot| same(spot.tint, BAD)), "red on a miss");
    assert!(frame_of(Tap::Hit).iter().all(|spot| same(spot.tint, ACCENT)), "gold on a hit");
    assert_eq!(frame_of(Tap::Hit).len(), 4, "four edges");
}

#[test]
fn the_frame_stands_inside_the_board() {
    for spot in frame_of(Tap::Miss) {
        assert!(spot.across >= 0.0 && spot.high >= 0.0, "starts on the board");
        assert!(spot.across + spot.wide <= cells_of() + 1e-4, "ends on the board");
        assert!(spot.high + spot.tall <= cells_of() + 1e-4, "ends under the top");
    }
}

#[test]
fn a_hit_throws_sparks_over_the_column_it_broke() {
    let lesson = lesson_at(Stage::Check, 0);
    let broke = cleared_of(&lesson) - 1;
    let sparks = sparks_of(&lesson, Tap::Hit);
    assert!(!sparks.is_empty(), "a hit sparks");
    let left = f32::from(u8::try_from(broke).unwrap_or(0));
    assert!(
        sparks.iter().all(|spot| spot.across >= left && spot.across + spot.wide <= left + 1.0),
        "inside the column"
    );
}

#[test]
fn a_miss_throws_no_sparks() {
    assert!(sparks_of(&lesson_at(Stage::Check, 0), Tap::Miss).is_empty(), "nothing broke");
}

#[test]
fn a_hit_on_a_streak_of_five_ten_and_twenty_cheers_louder() {
    assert_eq!(cheer_of(&streaking(5), Tap::Hit), Some("NICE!"), "five");
    assert_eq!(cheer_of(&streaking(10), Tap::Hit), Some("GREAT!"), "ten");
    assert_eq!(cheer_of(&streaking(20), Tap::Hit), Some("FURY!"), "twenty");
}

#[test]
fn no_cheer_between_milestones_or_without_a_hit() {
    assert_eq!(cheer_of(&streaking(4), Tap::Hit), None, "four is no milestone");
    assert_eq!(cheer_of(&streaking(5), Tap::Miss), None, "a miss does not cheer");
    assert_eq!(cheer_of(&streaking(5), Tap::Quiet), None, "a redraw does not cheer");
}

#[test]
fn the_combo_shows_from_two_in_a_row() {
    assert!(combo_of(&streaking(1)).is_none(), "one is no combo");
    let line = combo_of(&streaking(7));
    assert_eq!(line.map(|one| one.text.to_string()), Some("X7".to_owned()), "seven in a row");
}
