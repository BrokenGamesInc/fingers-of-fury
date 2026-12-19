#![doc = "Cucumber behaviour tests for the first lesson."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use cucumber::{World, given, then, when};
use game_core::{Key, Lesson, Player, Progress, Stage, next};

#[derive(Debug, Default, World)]
struct GameState {
    player: Player,
    lesson: Option<Lesson>,
    progress: Progress,
}

#[given("a new player with no progress")]
const fn a_new_player(world: &mut GameState) {
    world.player = Player::new();
    world.progress = Progress::new();
}

#[given("a player on the paddle stage")]
fn player_on_paddle(world: &mut GameState) {
    world.progress = Progress::new();
    for _ in 0..20 {
        world.progress = next(&world.progress, world.progress.expected.unwrap_or(Key::F));
    }
}

#[when("they start the first lesson")]
const fn start_first_lesson(world: &mut GameState) {
    world.lesson = Some(world.player.first_lesson());
}

#[when("they complete the home-row drill")]
fn complete_drill(world: &mut GameState) {
    for _ in 0..20 {
        world.progress = next(&world.progress, world.progress.expected.unwrap_or(Key::F));
    }
}

#[when("they complete the paddle mini-game")]
fn complete_paddle(world: &mut GameState) {
    for _ in 0..20 {
        world.progress = next(&world.progress, world.progress.expected.unwrap_or(Key::F));
    }
}

#[then("they see F and J as home keys")]
fn home_keys_shown(world: &mut GameState) {
    if world.lesson.is_none() {
        world.lesson = Some(world.player.first_lesson());
    }
    assert_eq!(world.lesson, Some(Lesson::HomeKeys), "the first lesson is home keys");
}

#[then("the paddle stage is unlocked")]
fn paddle_unlocked(world: &mut GameState) {
    assert_eq!(world.progress.stage, Stage::Paddle, "stage is paddle after drill");
}

#[then("the slice is complete")]
fn slice_complete(world: &mut GameState) {
    assert!(world.progress.is_complete(), "paddle taps finish the slice");
}

fn main() {
    futures::executor::block_on(GameState::cucumber().fail_on_skipped().run_and_exit("features"));
}
