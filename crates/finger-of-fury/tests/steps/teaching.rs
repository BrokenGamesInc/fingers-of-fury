#![doc = "The steps that read the teaching of one lesson out of what the game wrote."]

use super::keys::every_key;
use super::{Console, run};
use cucumber::then;

#[then("the game names itself")]
fn the_game_names_itself(world: &mut Console) {
    assert!(world.wrote.contains("Finger of Fury"), "the game writes its name");
}

#[then("the opening line names f")]
fn the_opening_names_f(world: &mut Console) {
    assert!(world.wrote.contains('f'), "the opening names the first key");
}

#[then("the game asks for a key")]
fn the_game_asks(world: &mut Console) {
    assert!(world.wrote.contains("tap"), "the game asks for a key");
}

#[then("the drill stays shut")]
fn the_drill_stays_shut(world: &mut Console) {
    assert!(!world.wrote.contains("drill"), "a key of another step does not teach this one");
}

#[then("the step keeps teaching")]
fn the_step_keeps_teaching(world: &mut Console) {
    assert!(world.wrote.contains("teach"), "an untaught byte leaves the step teaching");
}

#[then("the game is the same when run again")]
fn the_game_is_the_same(world: &mut Console) {
    let again = run(b"fffff");
    assert_eq!(world.wrote, again, "the game is deterministic");
}

#[then("the lesson is passed")]
fn the_lesson_is_passed(world: &mut Console) {
    assert!(world.wrote.contains("lesson passed"), "the whole lesson runs to its end");
}

#[then("the bot passes the lesson")]
fn the_bot_passes(world: &mut Console) {
    assert!(world.wrote.contains("lesson passed"), "the bot plays the lesson to its end");
}

#[then("the bot draws every step")]
fn the_bot_draws_every_step(world: &mut Console) {
    for step in 1..=game_core::LAST {
        assert!(world.wrote.contains(&format!("step {step}")), "the bot reaches step {step}");
    }
}

#[then("the bot finishes inside the guard")]
fn the_bot_finishes_inside_the_guard(world: &mut Console) {
    let drawn = world.wrote.lines().filter(|line| line.contains("tap ")).count();
    let guard = usize::try_from(game_core::GUARD).unwrap_or(0);
    assert!(drawn < guard, "the bot stops inside the guard, drew {drawn}");
}

#[then("the game teaches a top row key")]
fn the_game_teaches_the_top_row(world: &mut Console) {
    assert!(world.wrote.contains("tap q"), "the game reaches the Q key of the top row");
}

#[then("the game teaches every home row key")]
fn the_game_teaches_the_home_row(world: &mut Console) {
    for key in ['f', 'j', 'd', 'k', 's', 'l', 'a'] {
        let line = format!("tap {key}");
        assert!(world.wrote.contains(&line), "the game reaches the {key} key");
    }
}

#[then("the game teaches a bottom row key")]
fn the_game_teaches_the_bottom_row(world: &mut Console) {
    assert!(world.wrote.contains("tap z"), "the game reaches the Z key of the bottom row");
}

#[then("the game greets three lessons")]
fn the_game_greets_three_lessons(world: &mut Console) {
    let titles = world.wrote.lines().filter(|line| *line == "Finger of Fury").count();
    assert_eq!(titles, 3, "the game greets each of its three lessons");
}

#[then("the game opens on the key it saved")]
fn the_game_opens_on_the_key_it_saved(world: &mut Console) {
    let taught = every_key();
    let Some(letter) = first_teaching_key(&world.wrote) else {
        assert!(taught.is_empty(), "the game taught no key to read");
        return;
    };
    assert!(taught.contains(&letter), "the saved lesson opens on its own key, saw {letter}");
}

#[doc = "The key the first teaching line of the game named."]
#[must_use]
fn first_teaching_key(wrote: &str) -> Option<char> {
    let line = wrote.lines().find(|line| line.starts_with("teach step "))?;
    let tail = line.split("tap ").nth(1)?;
    tail.chars().next()
}

#[then("the catch asks a learned key")]
fn the_catch_asks_a_learned_key(world: &mut Console) {
    for line in world.wrote.lines().filter(|line| line.contains("catch step")) {
        let Some(letter) = line.split("tap ").nth(1).and_then(|tail| tail.chars().next()) else {
            continue;
        };
        assert!(every_key().contains(&letter), "the catch asks {letter} which the game teaches");
    }
}
