#![doc = "Cucumber steps for playing a round of a lesson."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use super::world::{GameState, finished_lesson};
use cucumber::{given, then, when};
use game_core::{Key, LIVES, Lesson, LessonId, Stage, on, round_play};

#[doc = "The step of the home keys the round steps open on."]
const STEP: usize = 4;

#[given("a round of the home keys is open")]
const fn round_open(world: &mut GameState) {
    world.lesson = round_play(Lesson { step: STEP, ..on(LessonId::HomeKeys) });
    world.lives = world.lesson.board.lives;
}

#[given("a finished lesson")]
fn lesson_finished(world: &mut GameState) {
    world.lesson = finished_lesson();
}

#[when("the player taps a key that does not close on the ball")]
fn tap_away(world: &mut GameState) {
    world.lesson.tap(Key::J);
}

#[when("the player loses every ball")]
fn lose_all(world: &mut GameState) {
    for _ in 0..LIVES {
        world.lesson.tap(Key::J);
    }
}

#[when("the player follows the keys the round asks, with a miss now and then")]
fn follow_with_misses(world: &mut GameState) {
    world.cleared = 1;
    for turn in 1..=40_u32 {
        let ask = world.lesson.asks();
        world.lesson.tap(if turn.is_multiple_of(5) { Key::J } else { ask });
        let held = !world.lesson.stage.playing() || standing(&world.lesson);
        world.cleared = world.cleared.min(i32::from(held));
    }
}

#[when("the player taps a key")]
fn tap_any(world: &mut GameState) {
    world.board = world.lesson.board;
    world.lesson.tap(Key::F);
}

#[doc = "Whether the column under the ball holds a block."]
const fn standing(lesson: &Lesson) -> bool {
    lesson.board.wall.used_at(lesson.board.ball.column)
}

#[then("the round has lost one life")]
fn one_life_lost(world: &mut GameState) {
    assert_eq!(world.lesson.board.lives, world.lives - 1, "the tap cost one life");
}

#[then("the step is back at its drill")]
fn back_at_drill(world: &mut GameState) {
    assert_eq!(world.lesson.stage, Stage::Verify, "the step went back to the drill");
}

#[then("the ball is over a block that stands")]
fn ball_over_block(world: &mut GameState) {
    assert_eq!(world.cleared, 1, "the ball never sat over an empty column");
}

#[then("the lesson is left as it was")]
fn lesson_unchanged(world: &mut GameState) {
    assert_eq!(world.lesson.board, world.board, "a finished lesson took no tap");
}
