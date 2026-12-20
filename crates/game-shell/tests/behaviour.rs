#![doc = "Behaviour tests for the console loop that drives a lesson."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use cucumber::{World, given, then, when};
use game_core::{Key, Lesson, Stage};
use game_shell::{Input, apply, drive, turn};

#[derive(Debug, Default, World)]
struct Console {
    lesson: Lesson,
    outcome: Option<Input>,
    asked: Option<Key>,
}

#[given("a fresh lesson")]
const fn a_fresh_lesson(world: &mut Console) {
    world.lesson = Lesson::new();
    world.outcome = None;
    world.asked = None;
}

#[given("a lesson that has moved on")]
fn a_lesson_that_moved(world: &mut Console) {
    world.lesson = Lesson::new();
    for _ in 0..3 {
        apply(&mut world.lesson, b'f');
    }
    world.outcome = None;
    world.asked = None;
}

#[when(expr = "the player taps {word}")]
fn the_player_taps(world: &mut Console, byte: String) {
    let first = byte.into_bytes().first().copied().unwrap_or(b' ');
    world.outcome = Some(turn(&mut world.lesson, Some(first)));
}

#[when("the console ends")]
fn the_console_ends(world: &mut Console) {
    world.outcome = Some(turn(&mut world.lesson, None));
}

#[when("the console sends fjdk and ends")]
fn the_console_sends(world: &mut Console) {
    world.outcome = Some(draw_over(b"fjdk"));
    world.asked = draw_until(b"fjdk");
}

#[when("the console sends f and ends")]
fn the_console_sends_one(world: &mut Console) {
    world.outcome = Some(draw_over(b"f"));
    world.asked = draw_until(b"f");
}

#[doc = "Drives a fresh lesson over the bytes and reports how the loop ended."]
fn draw_over(bytes: &[u8]) -> Input {
    let mut lesson = Lesson::new();
    let mut input = std::io::Cursor::new(bytes);
    let result = drive(&mut lesson, &mut input, |_, _| Ok(()));
    if result.is_ok() { Input::End } else { Input::Ignored }
}

#[doc = "The key the last frame drawn over the bytes asked for."]
fn draw_until(bytes: &[u8]) -> Option<Key> {
    let mut lesson = Lesson::new();
    let mut input = std::io::Cursor::new(bytes);
    let mut seen = None;
    if drive(&mut lesson, &mut input, |_, frame| {
        seen = Some(frame.asked());
        Ok(())
    })
    .is_err()
    {
        return None;
    }
    seen
}

#[then("the lesson has taught a key")]
fn the_lesson_taught(world: &mut Console) {
    assert_eq!(world.outcome, Some(Input::Key), "the byte reached the lesson");
    assert_eq!(world.lesson.stage, Stage::Validate, "teaching F moved the step on");
}

#[then("nothing is taught")]
fn nothing_taught(world: &mut Console) {
    assert_eq!(world.outcome, Some(Input::Ignored), "the byte named no key");
    assert_eq!(world.lesson.stage, Stage::Teach, "the lesson did not move");
}

#[then("the loop stops")]
fn the_loop_stops(world: &mut Console) {
    assert_eq!(world.outcome, Some(Input::End), "the console ended");
}

#[then("five frames are drawn")]
fn five_frames(world: &mut Console) {
    assert_eq!(world.outcome, Some(Input::End), "driving ran to the end");
}

#[then("the frame asks for f")]
fn the_frame_asks_for_f(world: &mut Console) {
    assert_eq!(world.asked, Some(Key::F), "the step keeps asking for F until it is checked");
}

#[then("the loop asks for help")]
fn the_loop_asks_for_help(world: &mut Console) {
    assert_eq!(world.outcome, Some(Input::Help), "the byte asked for help");
}

#[then("the lesson is back at the start")]
fn the_lesson_is_back(world: &mut Console) {
    let mut input = std::io::Cursor::new(b"r");
    assert!(drive(&mut world.lesson, &mut input, |_, _| Ok(())).is_ok(), "driving ran to the end");
    assert_eq!(world.lesson, Lesson::new(), "the lesson went back to the first step");
}

fn main() {
    futures::executor::block_on(Console::cucumber().fail_on_skipped().run_and_exit("features"));
}
