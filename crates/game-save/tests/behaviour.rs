#![doc = include_str!("../docs/targets/behaviour.md")]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]

use cucumber::{World, given, then, when};
use game_core::LessonId;
use game_save::{Progress, read, write};
use std::path::PathBuf;

#[derive(Debug, Default, World)]
struct Saves {
    held: Progress,
}

#[given("a player with no save")]
fn no_save(world: &mut Saves) {
    world.held = Progress::default();
}

#[given("a player whose save continues on the last row")]
const fn on_the_last_row(world: &mut Saves) {
    world.held = Progress { found: true, lesson: LessonId::Last, score: 0 };
}

#[when("the player passes the home row")]
fn passes_home(world: &mut Saves) {
    world.held = world.held.kept(LessonId::HomeKeys, 10);
}

#[when("the player passes the top row")]
fn passes_top(world: &mut Saves) {
    world.held = world.held.kept(LessonId::TopRow, 10);
}

#[when("the save is written and read back")]
fn written_and_read(world: &mut Saves) {
    let path = PathBuf::from("target").join("game-save-behaviour").join("save.txt");
    assert!(write(&path, world.held).is_ok(), "the save is written");
    world.held = read(&path).unwrap_or_default();
}

#[then("the save continues on the top row")]
fn continues_on_top(world: &mut Saves) {
    assert_eq!(world.held.lesson, LessonId::TopRow, "the save continues on the top row");
}

#[then("the save continues on the last row")]
fn continues_on_last(world: &mut Saves) {
    assert_eq!(world.held.lesson, LessonId::Last, "the save continues on the last row");
}

fn main() {
    futures::executor::block_on(Saves::cucumber().fail_on_skipped().run_and_exit("features"));
}
