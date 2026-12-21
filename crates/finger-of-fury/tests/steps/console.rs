#![doc = "The world cucumber hands to each step, and the runs it drives."]

use cucumber::{World, given, when};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[doc = "The path of the built executable, set by cargo for integration tests."]
const PROGRAM: &str = env!("CARGO_BIN_EXE_finger-of-fury");

#[doc = "The world cucumber hands to each step."]
#[derive(Debug, Default, World)]
pub(crate) struct Console {
    #[doc = "Everything the game wrote, empty when the process could not be driven."]
    pub(crate) wrote: String,
}

#[doc = "How many keys a player is allowed to answer before the lesson is assumed stuck."]
pub(crate) const REACH: usize = 400;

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

#[when("the player answers every key the game asks for")]
fn the_player_answers(world: &mut Console) {
    world.wrote = played_by_asking(REACH);
}

#[when("the game is run with the bot")]
fn the_game_runs_with_the_bot(world: &mut Console) {
    world.wrote = run_with("--bot");
}

#[when(expr = "a saved {word} lesson is opened")]
fn a_saved_lesson_is_opened(world: &mut Console, row: String) {
    let dir = fresh_dir();
    saved_as(&dir, &row);
    world.wrote = driven_in(&dir);
}

#[doc = "Runs the game in `dir` with the bot and returns what it wrote."]
fn driven_in(dir: &Path) -> String {
    attempt_in(dir, &["--bot".to_string()], b"").unwrap_or_default()
}

#[doc = "Runs the game with the given arguments and returns what it wrote."]
pub(crate) fn run_with(flag: &str) -> String {
    boxed(&[flag.to_string()], b"")
}

#[doc = "Runs the game on `input`, or None when the process cannot be driven."]
pub(crate) fn run(input: &[u8]) -> String {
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

#[doc = "Answers each key the game asks for, until the lesson passes or the guard runs out."]
fn played_by_asking(limit: usize) -> String {
    let mut sent = Vec::new();
    let mut wrote = String::new();
    for _ in 0..limit {
        wrote = run(&sent);
        if wrote.contains("lesson passed") {
            break;
        }
        let Some(key) = super::keys::last_asked(&wrote) else { break };
        sent.push(key);
    }
    wrote
}

#[doc = "Puts one saved lesson in `dir`, so the game opens on that row."]
fn saved_as(dir: &Path, row: &str) {
    std::fs::write(dir.join("save.txt"), row).ok();
}
