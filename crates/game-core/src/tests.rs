use super::*;

#[doc = "The three rows the game teaches, in the order a player meets them."]
const ROWS: [LessonId; 3] = [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last];

#[doc = "A lesson every step has been scored."]
fn all_done() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < LAST * 20 {
        let key = lesson.asks();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

#[doc = "How many steps the home row lesson scores, as a count."]
fn steps_scored() -> u32 {
    u32::try_from(steps_of(LessonId::HomeKeys)).unwrap_or(0)
}

#[test]
fn a_new_player_starts_first_lesson() {
    assert_eq!(Lesson::new().id, LessonId::HomeKeys, "a new player starts with home keys");
}

#[test]
fn starting_a_lesson_teaches_its_first_key() {
    let lesson = Lesson::new();
    assert_eq!(lesson.step, FIRST, "the lesson opens on the first step");
    assert_eq!(lesson.key(), Key::F, "the first key is F");
}

#[test]
fn teaching_walks_every_step() {
    let lesson = all_done();
    assert!(lesson.run.correct > steps_scored(), "the steps and the round both score");
    assert!(lesson.done(), "the lesson ends when every step is scored");
}

#[test]
fn a_step_only_teaches_its_own_key() {
    let mut lesson = Lesson::new();
    for key in keys_of_home() {
        if key != Key::F {
            lesson.tap(key);
        }
    }
    assert_eq!(lesson.stage, Stage::Teach, "an unknown key does not move the step");
}

#[doc = "The keys the steps up to one step teach, on one row."]
fn keys_on(id: LessonId, step: usize) -> Vec<Key> {
    learned_on(id, step)
}

#[doc = "True when every key one step asks for sits on the row it teaches."]
fn asks_only_learned(id: LessonId, step: usize) -> bool {
    let learned = keys_on(id, steps_of(id));
    keys_on(id, step).iter().all(|key| learned.contains(key))
}

#[test]
fn the_drill_asks_only_for_learned_keys() {
    for id in ROWS {
        for step in FIRST..=steps_of(id) {
            assert!(asks_only_learned(id, step), "step {step} of {id:?} asks a learned key");
        }
    }
}

#[test]
fn a_wrong_tap_never_scores_a_point() {
    let mut lesson = Lesson::new();
    lesson.tap(other(lesson.key()));
    assert_eq!(lesson.run.correct, 0, "a wrong key scores nothing");
    assert_eq!(lesson.run.missed, 1, "a wrong key counts as a miss");
}

#[test]
fn a_wrong_tap_lowers_the_accuracy() {
    let mut lesson = Lesson::new();
    lesson.tap(lesson.key());
    lesson.tap(other(lesson.key()));
    assert!(lesson.run.accuracy() < 100, "a wrong tap lowers the accuracy");
}

#[test]
fn the_lesson_passes_when_the_steps_are_scored_and_the_round_is_won() {
    assert!(all_done().passed(), "every step scored and every round won");
}

#[test]
fn a_lesson_that_never_played_does_not_pass() {
    assert!(!Lesson::new().passed(), "a lesson that never played is not passed");
}

#[test]
fn the_round_wins_when_the_wall_is_clear() {
    let board = Board { wall: Wall::empty(), ..Board::new() };
    assert!(board.won(), "an empty wall wins the round");
}

#[test]
fn the_round_is_lost_when_the_lives_run_out() {
    let mut board = Board::new();
    for _ in 0..4 {
        board = settle(&drop_ball(&board));
    }
    assert!(board.lost(), "no lives left loses the round");
}

#[test]
fn the_next_lesson_follows_a_pass() {
    assert_eq!(Lesson::new().next(), Some(LessonId::TopRow), "the top row follows the home row");
}

#[test]
fn scoring_follows_the_taps() {
    let mut run = Run::new();
    for _ in 0..5 {
        run = run.hit();
    }
    run = run.miss();
    assert_eq!(run.score(), 5, "five correct taps score five");
    assert_eq!(run.accuracy(), 83, "five of six is 83 percent");
    assert_eq!(run.best_streak(), 5, "the unbroken run was five");
}
