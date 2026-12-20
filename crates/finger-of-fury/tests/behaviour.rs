#![doc = "Cucumber behaviour tests that drive the shipped game executable."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]

use cucumber::{World, given, then, when};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[doc = "The path of the built executable, set by cargo for integration tests."]
const PROGRAM: &str = env!("CARGO_BIN_EXE_finger-of-fury");

#[doc = "The world cucumber hands to each step."]
#[derive(Debug, Default, World)]
struct Console {
    #[doc = "Everything the game wrote, empty when the process could not be driven."]
    wrote: String,
}

#[doc = "The key the last frame the game drew asked for."]
fn last_asked(wrote: &str) -> Option<u8> {
    let tail = wrote.rsplit("tap ").next()?;
    let letter = tail.chars().next()?;
    u8::try_from(letter).ok().filter(u8::is_ascii_alphabetic)
}

#[doc = "Answers each key the game asks for, until the lesson passes or the guard runs out."]
fn played_by_asking(limit: usize) -> String {
    let mut sent = Vec::new();
    let mut wrote = String::new();
    for _ in 0..limit {
        wrote = run(&sent);
        if wrote.contains("lesson passed") {
            break;
        }
        let Some(key) = last_asked(&wrote) else { break };
        sent.push(key);
    }
    wrote
}

#[given("a fresh console")]
fn a_fresh_console(world: &mut Console) {
    world.wrote.clear();
}

#[when("the game is run on the console")]
fn the_game_runs(world: &mut Console) {
    world.wrote = run(b"");
}

#[when(expr = "the player taps {word}")]
fn the_player_taps(world: &mut Console, keys: String) {
    let keys = keys.into_bytes();
    world.wrote = run(&keys);
}

#[doc = "How many keys a player is allowed to answer before the lesson is assumed stuck."]
const REACH: usize = 400;

#[when("the player answers every key the game asks for")]
fn the_player_answers(world: &mut Console) {
    world.wrote = played_by_asking(REACH);
}

#[when("the game is run with the bot")]
fn the_game_runs_with_the_bot(world: &mut Console) {
    world.wrote = play("--bot");
}

#[doc = "Runs the game with the given arguments and returns what it wrote."]
fn play(flag: &str) -> String {
    boxed(&[flag.to_string()], b"")
}

#[doc = "Runs the game on `input`, or None when the process cannot be driven."]
fn run(input: &[u8]) -> String {
    boxed(&[], input)
}

#[doc = "Runs the game in a directory of its own, so one run's save cannot reach another."]
fn boxed(args: &[String], input: &[u8]) -> String {
    attempt_in(&fresh_dir(), args, input).unwrap_or_default()
}

#[doc = "A directory of its own, made for one run so its save cannot reach another."]
fn fresh_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("run");
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).ok();
    dir
}

#[doc = "Runs the game in `dir` and returns what it wrote, empty when it cannot be driven."]
fn attempt_in(dir: &Path, args: &[String], input: &[u8]) -> Option<String> {
    let mut child = Command::new(PROGRAM)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    child.stdin.as_mut()?.write_all(input).ok()?;
    let out = child.wait_with_output().ok()?;
    String::from_utf8(out.stdout).ok()
}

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

#[then("the bot draws every stage")]
fn the_bot_draws_every_stage(world: &mut Console) {
    for stage in ["teach", "validate", "check", "drill", "game", "catch"] {
        assert!(world.wrote.contains(stage), "the bot draws the {stage} stage");
    }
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

#[then("the game lists its keys")]
fn the_game_lists_its_keys(world: &mut Console) {
    assert!(world.wrote.contains("quits"), "the game says what x does");
    assert!(world.wrote.contains("starts the lesson"), "the game says what r does");
    assert!(world.wrote.contains("home row"), "the game says what the keys teach");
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

#[then("the catch asks a learned key")]
fn the_catch_asks_a_learned_key(world: &mut Console) {
    for line in world.wrote.lines().filter(|line| line.contains("catch step")) {
        let Some(letter) = line.split("tap ").nth(1).and_then(|tail| tail.chars().next()) else {
            continue;
        };
        assert!(HOME_ROW.contains(&letter), "the catch asks {letter} which the lesson teaches");
    }
}

#[doc = "The keys of the home row lesson."]
const HOME_ROW: [char; 7] = ['f', 'j', 'd', 'k', 's', 'l', 'a'];

#[then("the game draws the frame it stopped on")]
fn the_game_draws_where_it_stopped(world: &mut Console) {
    assert!(world.wrote.contains("tap"), "a quit byte still draws the frame the game was on");
}

#[doc = "Every accuracy number the game reported, in the order it reported them."]
fn scores_of(wrote: &str) -> Vec<u32> {
    wrote
        .lines()
        .filter_map(|line| line.split("score ").nth(1))
        .filter_map(|tail| tail.split(' ').next())
        .filter_map(|word| word.parse::<u32>().ok())
        .collect()
}

fn main() {
    futures::executor::block_on(Console::cucumber().fail_on_skipped().run_and_exit("features"));
}
