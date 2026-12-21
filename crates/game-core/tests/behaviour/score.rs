#![doc = "Cucumber steps for scoring a run of taps."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use super::world::GameState;
use cucumber::{given, then, when};
use game_core::Run;

#[given("a player who tapped nothing")]
const fn no_taps(world: &mut GameState) {
    world.run = Run::new();
}

#[given(expr = "a player who tapped {int} keys correctly")]
const fn tapped_correctly(world: &mut GameState, count: i32) {
    world.run = taps_then_misses(count, 0);
}

#[given(expr = "a player who tapped {int} keys correctly and missed {int}")]
const fn tapped_and_missed(world: &mut GameState, correct: i32, missed: i32) {
    world.run = taps_then_misses(correct, missed);
}

#[given(expr = "a player who tapped {int} correctly then missed {int} then tapped {int} correctly")]
const fn taps_broken_then_saved(world: &mut GameState, first: i32, missed: i32, second: i32) {
    let run = taps_then_misses(first, missed);
    let run = tapped_more(run, second);
    world.run = run;
}

#[doc = "The run with `more` more correct taps on the end."]
const fn tapped_more(run: Run, more: i32) -> Run {
    let mut run = run;
    let mut index = 0;
    while index < more {
        run = run.hit();
        index += 1;
    }
    run
}

#[doc = "The run of `correct` hits, `missed` misses and `correct` more hits."]
const fn taps_then_misses(correct: i32, missed: i32) -> Run {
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

#[when("the run is scored")]
const fn score_run(world: &mut GameState) {
    let state = world;
    state.score = state.run.score();
    state.accuracy = state.run.accuracy();
    state.best = state.run.best_streak();
}

#[then(expr = "the score is {int}")]
fn score_is(world: &mut GameState, expected: u32) {
    assert_eq!(world.score, expected, "the score counts the correct taps");
}

#[then(expr = "the accuracy is {int}")]
fn accuracy_is(world: &mut GameState, expected: u32) {
    assert_eq!(world.accuracy, expected, "accuracy is the share of correct taps");
}

#[then(expr = "the best streak is {int}")]
fn streak_is(world: &mut GameState, expected: u32) {
    assert_eq!(world.best, expected, "the streak counts unbroken taps");
}
