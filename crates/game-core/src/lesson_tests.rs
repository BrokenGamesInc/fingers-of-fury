use super::*;

#[doc = "A lesson every step has been scored."]
fn all_done() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < guard_for() {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

#[doc = "A generous tap count for a full run through the lesson."]
fn guard_for() -> usize {
    LAST * 20
}

#[doc = "A lesson at the given step and stage."]
const fn at(step: usize, stage: Stage) -> Lesson {
    Lesson { step, stage, ..Lesson::new() }
}

#[doc = "How many steps the lesson scores, as a count."]
fn steps_scored() -> u32 {
    u32::try_from(LAST).unwrap_or(0)
}

#[test]
fn a_new_lesson_teaches_its_first_key() {
    let lesson = Lesson::new();
    assert_eq!(lesson.step, FIRST, "the lesson opens on the first step");
    assert_eq!(lesson.key(), Key::F, "the first key taught is F");
}

#[test]
fn a_fresh_lesson_is_not_done() {
    assert_eq!(Lesson::new().stage, Stage::Teach, "a fresh lesson is teaching");
    assert!(!Lesson::new().done(), "a fresh lesson is not finished");
}

#[test]
fn every_step_names_a_key_of_the_home_row() {
    for step in FIRST..=LAST {
        assert!(keys_of_home().contains(&step_key(step)), "step {step} teaches a home key");
    }
}

#[test]
fn no_two_steps_teach_the_same_key() {
    let keys = learned(LAST);
    for (index, key) in keys.iter().enumerate() {
        assert!(!keys[index + 1..].contains(key), "each step teaches a new key");
    }
}

#[test]
fn the_learned_keys_grow_one_per_step() {
    assert_eq!(learned(FIRST).len(), 1, "the first step teaches F");
    assert_eq!(learned(LAST).len(), LAST, "every step adds one key");
}

#[test]
fn a_learned_key_is_never_unlearned() {
    let wide = learned(LAST);
    for step in FIRST..LAST {
        for key in learned(step) {
            assert!(wide.contains(&key), "what is learned stays learned");
        }
    }
}

#[test]
fn a_correct_tap_moves_to_the_next_stage() {
    let mut lesson = Lesson::new();
    lesson.tap(lesson.key());
    assert_eq!(lesson.stage, Stage::Validate, "a correct tap validates the key");
}

#[test]
fn a_wrong_tap_holds_the_step() {
    let mut lesson = Lesson::new();
    let wrong = other(lesson.key());
    lesson.tap(wrong);
    assert_eq!(lesson.stage, Stage::Teach, "a wrong tap leaves the stage alone");
    assert_eq!(lesson.step, FIRST, "a wrong tap leaves the step alone");
}

#[test]
fn a_step_walks_teach_validate_check_verify() {
    let mut lesson = at(FIRST, Stage::Teach);
    lesson.tap(lesson.key());
    lesson.tap(lesson.key());
    lesson.tap(lesson.key());
    assert_eq!(lesson.stage, Stage::Verify, "three correct taps reach the drill");
}

#[test]
fn the_verify_stage_asks_for_the_key_of_its_step() {
    let lesson = at(3, Stage::Verify);
    assert_eq!(lesson.asked(), Key::D, "the drill asks for the key the step teaches");
}

#[test]
fn the_left_count_starts_full_and_counts_down() {
    assert_eq!(at(FIRST, Stage::Verify).left(), STEP_TAPS, "a fresh drill wants the full count");
    let full = Lesson { taps: STEP_TAPS, ..at(FIRST, Stage::Verify) };
    assert_eq!(full.left(), 0, "the drill is full");
}

#[test]
fn the_finger_names_the_key_of_the_step() {
    assert_eq!(at(3, Stage::Teach).finger(), Finger::LeftMiddle, "the left middle reaches D");
}

#[test]
fn the_round_of_a_step_grows_with_what_is_learned() {
    assert!(round_for(FIRST).wall.used_at(0), "the first round has a column to clear");
    assert!(!round_for(FIRST).wall.used_at(1), "the first round stands one column only");
    assert!(round_for(LAST).wall.used_at(6), "the last round stands the whole wall");
}

#[test]
fn the_last_round_stands_every_column() {
    let board = round_for(LAST);
    assert!(board.wall.used(), "the last round has blocks to clear");
    assert!(!board.won(), "a fresh round is not won");
}

#[test]
fn a_round_starts_with_the_paddle_short_of_the_ball() {
    let board = round_for(FIRST);
    assert_ne!(board.paddle, board.ball.column, "the paddle starts short of the ball");
    assert_eq!(board.paddle.abs_diff(board.ball.column), 1, "one tap can reach the ball");
}

#[test]
fn the_lesson_is_done_when_every_step_is_scored() {
    let lesson = all_done();
    assert!(lesson.done(), "walking every step finishes the lesson");
    assert_eq!(lesson.step, LAST, "the lesson ends on the last step");
}

#[test]
fn a_round_scores_the_taps_that_hit_the_ball() {
    let lesson = all_done();
    assert!(lesson.run.correct > steps_scored(), "the round taps score on top of the steps");
}

#[test]
fn a_lesson_with_no_misses_keeps_its_accuracy() {
    assert_eq!(all_done().run.accuracy(), 100, "a clean run stays at full accuracy");
}

#[test]
fn a_wrong_tap_never_scores() {
    let mut lesson = at(FIRST, Stage::Teach);
    lesson.tap(other(lesson.key()));
    assert_eq!(lesson.run.correct, 0, "a wrong tap scores nothing");
}

#[test]
fn a_won_round_passes_the_lesson() {
    let board = Board { wall: Wall::empty(), ..Board::new() };
    let lesson = Lesson { board, ..all_done() };
    assert!(lesson.passed(), "a scored lesson with a clear wall passes");
}

#[test]
fn a_clear_round_alone_does_not_pass_the_lesson() {
    assert!(!Lesson::new().passed(), "the round alone is not the lesson");
}

#[test]
fn a_drill_tap_scores_the_key() {
    let mut lesson = at(FIRST, Stage::Verify);
    lesson.tap(lesson.key());
    assert_eq!(lesson.run.correct, 1, "one correct drill tap scores one point");
}

#[test]
fn a_wrong_key_in_the_drill_scores_a_miss() {
    let mut lesson = at(FIRST, Stage::Verify);
    lesson.tap(other(lesson.key()));
    assert_eq!(lesson.run.missed, 1, "a wrong key during the drill is a miss");
    assert_eq!(lesson.run.correct, 0, "a wrong key during the drill scores nothing");
}

#[test]
fn a_teaching_tap_scores_the_key() {
    let mut lesson = at(FIRST, Stage::Teach);
    lesson.tap(lesson.key());
    assert_eq!(lesson.run.correct, 1, "one correct teaching tap scores one point");
}

#[test]
fn a_round_tap_scores_the_key() {
    let lesson = round_play(at(FIRST, Stage::Game));
    assert!(lesson.run.correct == 0, "a fresh round has scored nothing yet");
    let mut lesson = lesson;
    lesson.tap(lesson.asked());
    assert_eq!(lesson.run.correct, 1, "a round tap that lands scores one point");
}

#[test]
fn a_passed_lesson_names_the_lesson_after_it() {
    let lesson = all_done();
    assert!(lesson.passed(), "the walked lesson has passed");
    assert_eq!(lesson.next(), Some(LessonId::TopRow), "the top row follows the home row");
}

#[test]
fn moving_on_starts_the_next_lesson() {
    let lesson = all_done().moved_on().unwrap_or_default();
    assert_eq!(lesson.id, LessonId::TopRow, "moving on opens the top row lesson");
    assert_eq!(lesson.step, FIRST, "the next lesson opens on its first step");
    assert_eq!(lesson.stage, Stage::Teach, "the next lesson teaches its first key");
}

#[test]
fn moving_on_keeps_nothing_of_the_last_run() {
    let lesson = all_done().moved_on().unwrap_or_default();
    assert_eq!(lesson.taps, 0, "a new lesson starts with no drill taps");
    assert_eq!(lesson.run.correct, 0, "a new lesson scores nothing yet");
}

#[test]
fn a_lesson_not_passed_cannot_move_on() {
    assert_eq!(Lesson::new().moved_on(), None, "a fresh lesson has nothing to move on to");
}

#[test]
fn the_last_lesson_has_no_lesson_after_it() {
    let lesson = Lesson { id: LessonId::Last, ..all_done() };
    assert_eq!(lesson.moved_on(), None, "the last lesson ends the game");
}

#[test]
fn the_round_keys_are_the_home_keys() {
    assert_eq!(round_keys(), keys_of_home(), "the round stays on the learned keys");
}

#[test]
fn a_round_asks_only_learned_keys() {
    for step in FIRST..=LAST {
        for key in learned(step) {
            assert!(keys_of_home().contains(&key), "step {step} asks a home key");
        }
    }
}
