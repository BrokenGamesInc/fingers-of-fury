#![doc = "Cucumber behaviour tests for the lesson, the teaching steps, the score and the block breaker."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
mod board;
mod lesson;
mod round;
mod rows;
#[path = "../common/run.rs"]
mod run;
mod score;
mod world;

use cucumber::World;
use world::GameState;

fn main() {
    futures::executor::block_on(GameState::cucumber().fail_on_skipped().run_and_exit("features"));
}
