#![doc = "The steps that read the stages, the scores and the catch out of what the game wrote."]

use super::Console;
use super::keys::scores_of;
use cucumber::then;

#[then("the game shows the score")]
fn the_game_shows_the_score(world: &mut Console) {
    assert!(world.wrote.contains("score"), "a tap reports the score");
}

#[then("the game shows the taps left")]
fn the_game_shows_the_left(world: &mut Console) {
    assert!(world.wrote.contains("left"), "a tap reports the taps left");
}

#[then("the key is validated")]
fn the_key_is_validated(world: &mut Console) {
    assert!(world.wrote.contains("validate"), "one correct tap validates the key");
}

#[then("the key is checked")]
fn the_key_is_checked(world: &mut Console) {
    assert!(world.wrote.contains("check"), "a second correct tap checks the key");
}

#[then("the drill is open")]
fn the_drill_is_open(world: &mut Console) {
    assert!(world.wrote.contains("drill"), "a third correct tap opens the drill");
}

#[then("the round is open")]
fn the_round_is_open(world: &mut Console) {
    assert!(world.wrote.contains("game"), "a full drill opens the round");
}

#[then("the bot draws every stage")]
fn the_bot_draws_every_stage(world: &mut Console) {
    for stage in ["teach", "validate", "check", "drill", "game", "catch"] {
        assert!(world.wrote.contains(stage), "the bot draws the {stage} stage");
    }
}

#[then("the game lists its keys")]
fn the_game_lists_its_keys(world: &mut Console) {
    assert!(world.wrote.contains("quits"), "the game says what a dot does");
    assert!(world.wrote.contains("starts the lesson"), "the game says what a bang does");
    assert!(world.wrote.contains("type the letter"), "the game says what the keys do");
}

#[then("the game stops")]
fn the_game_stops(world: &mut Console) {
    assert!(world.wrote.contains("tap"), "the game drew the frame it was on");
}

#[then("the game teaches the first key again")]
fn the_game_teaches_again(world: &mut Console) {
    let last = world.wrote.lines().rev().find(|line| line.contains("step 1")).unwrap_or("");
    assert!(last.contains("step 1"), "the restart put the lesson back on step 1");
}

#[then("the game shows a score above zero")]
fn the_game_scores_the_drill(world: &mut Console) {
    assert!(scores_of(&world.wrote).iter().any(|score| *score > 0), "a scored tap lifts the score");
}

#[then("the accuracy drops below one hundred")]
fn the_accuracy_drops(world: &mut Console) {
    assert!(
        scores_of(&world.wrote).iter().any(|score| *score < 100),
        "a wrong tap lowers the accuracy"
    );
}

#[then("the game draws the score stage")]
fn the_game_draws_the_score(world: &mut Console) {
    assert!(world.wrote.contains("score step"), "the lesson draws the score stage");
}

#[then("the game opens the catch")]
fn the_game_opens_the_catch(world: &mut Console) {
    assert!(world.wrote.contains("catch"), "the last step of a lesson plays the catch");
}

#[then("the catch counts its letters")]
fn the_catch_counts_its_letters(world: &mut Console) {
    assert!(world.wrote.contains("catch "), "the catch reports the letters it owes");
    assert!(
        world.wrote.lines().any(|line| line.ends_with("catch 1 left")),
        "the catch counts down"
    );
}

#[then("a wrong catch letter holds the step")]
fn a_wrong_catch_letter_holds(world: &mut Console) {
    let caught = world.wrote.lines().filter(|line| line.contains("catch step")).count();
    assert!(caught > 1, "a miss leaves the catch open, drew {caught} catch lines");
}

#[then("the game draws the frame it stopped on")]
fn the_game_draws_where_it_stopped(world: &mut Console) {
    assert!(world.wrote.contains("tap"), "a quit byte still draws the frame the game was on");
}
