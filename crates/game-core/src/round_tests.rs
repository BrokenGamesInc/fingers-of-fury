use super::*;
use crate::round::round_for;

const ROWS: [LessonId; 3] = [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last];

#[doc = "A lesson whose round of one step is open."]
fn round_of(id: LessonId, step: usize) -> Lesson {
    round_play(Lesson { step, ..on(id) })
}

#[doc = "Follows what the round asks until it ends, and returns how many taps it took."]
fn followed(lesson: &mut Lesson) -> usize {
    let mut taps = 0;
    while lesson.stage.playing() && taps < 80 {
        let key = lesson.asks();
        lesson.tap(key);
        taps += 1;
    }
    taps
}

#[test]
fn a_round_ends_after_taps_that_miss_the_ball() {
    let mut lesson = round_of(LessonId::HomeKeys, 4);
    lesson.tap(Key::J);
    lesson.tap(Key::J);
    assert!(followed(&mut lesson) < 80, "following the asked key always ends the round");
    assert!(!lesson.stage.playing(), "the round is over");
}

#[doc = "Taps 60 times, one tap in four on a key that is not asked, and says whether a standing column held the ball whenever the round ran."]
fn ball_kept_on_the_wall(id: LessonId, step: usize) -> bool {
    let mut lesson = round_of(id, step);
    let mut seed = 7_u32;
    (0..60).all(|_| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let ask = lesson.asks();
        lesson.tap(if (seed >> 16).is_multiple_of(4) { other(ask) } else { ask });
        !lesson.stage.playing() || lesson.board.wall.used_at(lesson.board.ball.column)
    })
}

#[test]
fn the_ball_always_sits_over_a_standing_column() {
    for id in ROWS {
        for step in 1..=steps_of(id) {
            assert!(ball_kept_on_the_wall(id, step), "{id:?} {step}: ball on an empty column");
        }
    }
}

#[test]
fn a_tap_that_does_not_close_on_the_ball_costs_a_life() {
    let mut lesson = round_of(LessonId::HomeKeys, 4);
    lesson.tap(Key::J);
    assert_eq!(lesson.board.lives, LIVES - 1, "a tap away from the ball costs a life");
    assert_eq!(lesson.run.missed, 1, "the tap counts as a miss");
}

#[test]
fn a_tap_toward_the_ball_costs_nothing() {
    let mut lesson = round_of(LessonId::HomeKeys, 4);
    let key = lesson.asks();
    lesson.tap(key);
    assert_eq!(lesson.board.lives, LIVES, "the asked key keeps every life");
    assert_eq!(lesson.run.missed, 0, "the asked key is no miss");
}

#[test]
fn three_lost_balls_send_the_step_back_to_its_drill() {
    let mut lesson = round_of(LessonId::HomeKeys, 3);
    for _ in 0..LIVES {
        lesson.tap(Key::J);
    }
    assert_eq!(lesson.stage, Stage::Verify, "the step goes back to the drill");
    assert_eq!(lesson.taps, 0, "the drill count starts again");
    assert_eq!(lesson.board, round_for(3), "the round is set up again");
}

#[test]
fn a_lost_ball_leaves_the_ball_over_a_block() {
    let board = settle(&drop_ball(&round_for(3)));
    assert!(board.wall.used_at(board.ball.column), "the ball sits over a block after a fall");
    assert_ne!(board.paddle, board.ball.column, "the paddle serves from beside the ball");
}

#[test]
fn a_paddle_off_the_ball_clears_nothing() {
    let board = Board { paddle: 1, ..round_for(4) };
    assert_eq!(settle(&board).wall, board.wall, "a block clears only under the ball");
}

#[test]
fn a_cleared_block_sends_the_ball_to_the_next_standing_column() {
    let board = Board { ball: Ball { column: 6, fallen: false }, paddle: 6, ..round_for(4) };
    let wall = Wall::standing(4).cleared(3);
    let settled =
        settle(&Board { wall, ball: Ball { column: 2, fallen: false }, paddle: 2, ..board });
    assert_eq!(settled.ball.column, 0, "the ball wraps to the first column still standing");
}

#[test]
fn a_finished_lesson_ignores_more_taps() {
    let mut lesson = Lesson::new();
    while !lesson.done() {
        let key = lesson.asks();
        lesson.tap(key);
    }
    let before = lesson;
    for _ in 0..20 {
        lesson.tap(Key::F);
    }
    assert_eq!(lesson, before, "taps after the end change nothing");
}

#[test]
fn a_round_only_asks_keys_the_player_has_learned() {
    for id in ROWS {
        for step in 1..=steps_of(id) {
            let mut lesson = round_of(id, step);
            let learned = lesson.learned();
            let mut taps = 0;
            while lesson.stage.playing() && taps < 80 {
                let ask = lesson.asks();
                assert!(
                    learned.contains(&ask),
                    "{id:?} step {step} asks {ask:?} before it is taught"
                );
                lesson.tap(ask);
                taps += 1;
            }
        }
    }
}
