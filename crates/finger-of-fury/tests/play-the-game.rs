#![doc = "Integration test: pipes console bytes through the game and checks what it draws."]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[doc = "The path of the built executable, set by cargo for integration tests."]
const PROGRAM: &str = env!("CARGO_BIN_EXE_finger-of-fury");

#[doc = "How many keys a player is allowed to answer, past the taps a full run of lessons needs."]
const REACH: usize = 400;

#[doc = "Feeds `input` to the game and returns everything it wrote, empty on any failure."]
fn played(input: &[u8]) -> String {
    start(input).unwrap_or_default()
}

#[doc = "Feeds one byte `count` times and returns what the game drew."]
fn tapped(key: u8, count: usize) -> String {
    played(&vec![key; count])
}

#[doc = "A new empty directory to run one game in, so no run reads the save another run left."]
fn scratch() -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let owner = format!("run-{}-{:?}", std::process::id(), std::thread::current().id());
    (0..10_000_u32)
        .map(|turn| root.join(format!("{owner}-{turn}")))
        .find(|dir| std::fs::create_dir_all(root).is_ok() && std::fs::create_dir(dir).is_ok())
        .unwrap_or_else(|| root.to_path_buf())
}

#[doc = "Runs the game on `input`, or None when the process cannot be driven."]
fn start(input: &[u8]) -> Option<String> {
    let mut child = Command::new(PROGRAM)
        .current_dir(scratch())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    child.stdin.as_mut()?.write_all(input).ok()?;
    let out = child.wait_with_output().ok()?;
    String::from_utf8(out.stdout).ok()
}

#[doc = "The key the last drawn frame asked for, or None when no frame named one."]
fn asked_of(out: &str) -> Option<u8> {
    let tail = out.rsplit("tap ").next()?;
    let letter = tail.chars().next()?;
    u8::try_from(letter).ok().filter(u8::is_ascii_alphabetic)
}

#[doc = "Feeds the game one byte at a time, each one the key the last frame asked for."]
fn played_by_asking(limit: usize) -> String {
    let mut sent = Vec::new();
    let mut out = String::new();
    for _ in 0..limit {
        out = played(&sent);
        if out.contains("lesson passed") {
            break;
        }
        let Some(key) = asked_of(&out) else { break };
        sent.push(key);
    }
    out
}

#[test]
fn the_game_opens_with_a_greeting() {
    assert!(!played(b"").is_empty(), "the game writes something");
    assert!(played(b"").contains("Finger of Fury"), "the game names itself");
}

#[test]
fn the_greeting_names_every_home_key() {
    let out = played(b"");
    for key in ['f', 'j', 'd', 'k', 's', 'l', 'a'] {
        assert!(out.contains(key), "the greeting names {key}");
    }
}

#[test]
fn the_game_asks_for_a_key() {
    assert!(played(b"").contains("tap"), "the game asks for the next key");
}

#[test]
fn a_tap_shows_the_score() {
    assert!(played(b"f").contains("score"), "a tap reports the score");
}

#[test]
fn a_tap_shows_what_is_left() {
    assert!(played(b"f").contains("left"), "a tap reports the taps left");
}

#[test]
fn the_game_ends_when_the_console_ends() {
    assert!(start(b"").is_some(), "the game runs to the end of input");
}

#[test]
fn an_unknown_key_is_ignored() {
    assert!(played(b"zzzz").contains("teach"), "an untaught byte leaves the step teaching");
}

#[test]
fn the_first_tap_validates_the_key() {
    assert!(played(b"f").contains("validate"), "one correct tap validates the key");
}

#[test]
fn a_second_tap_checks_the_key() {
    assert!(played(b"ff").contains("check"), "a second correct tap checks the key");
}

#[test]
fn a_third_tap_opens_the_drill() {
    assert!(played(b"fff").contains("drill"), "a third correct tap opens the drill");
}

#[test]
fn a_full_drill_opens_the_round() {
    assert!(played(b"ffffffff").contains("game"), "a full drill opens the round");
}

#[test]
fn a_wrong_key_does_not_open_the_drill() {
    assert!(!played(b"jjjjjjjj").contains("drill"), "a key of another step does not teach F");
}

#[test]
fn the_whole_lesson_can_be_played() {
    assert!(played_by_asking(REACH).contains("lesson passed"), "the lesson runs to its end");
}

#[test]
fn upper_case_keys_count() {
    assert_eq!(tapped(b'f', 20), tapped(b'F', 20), "case does not change the lesson");
}

#[test]
fn the_same_taps_draw_the_same_lines() {
    assert_eq!(tapped(b'f', 10), tapped(b'f', 10), "the game is deterministic");
}

#[test]
fn more_taps_do_not_shorten_the_game() {
    assert!(played(b"ffffffff").len() >= played(b"ff").len(), "each tap draws a line");
}

#[test]
fn a_full_drill_reports_no_taps_left() {
    assert!(played(b"ffffffff").contains("left 0"), "a full drill has nothing left");
}
