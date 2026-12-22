#![doc = "The tests that walk a lesson on one key press at a time."]

use crate::loop_run::Screen;
use crate::loop_run_tests::playing;
use game_core::{Key, Stage};

#[doc = "A screen that has had the same key pressed five times."]
pub(crate) fn drilled() -> Screen {
    let mut held = playing();
    let key = held.lesson().key();
    for _ in 0..5 {
        held.press(key);
    }
    held
}

#[doc = "A screen that has had the same key pressed eight times."]
pub(crate) fn drilled_far() -> Screen {
    let mut held = playing();
    let key = held.lesson().key();
    for _ in 0..8 {
        held.press(key);
    }
    held
}

#[doc = "A fresh screen opens on a fresh lesson."]
#[test]
fn a_fresh_screen_opens_on_a_fresh_lesson() {
    let held = playing();
    assert_eq!(held.lesson().step, 1, "a fresh screen opens on the first step");
    assert_eq!(held.lesson().stage, Stage::Teach, "a fresh screen opens on the teach stage");
}

#[doc = "A key press walks the lesson from one stage to the next."]
#[test]
fn a_key_press_walks_the_lesson_on() {
    let mut held = playing();
    held.press(Key::F);
    assert_eq!(held.lesson().stage, Stage::Validate, "one press walks the step on");
}

#[doc = "Five presses of the step's key meet the drill count."]
#[test]
fn five_presses_of_the_step_key_meet_the_drill_count() {
    let held = drilled();
    assert_eq!(held.lesson().taps, 2, "five presses drill the step twice past the learn stages");
    assert_eq!(held.lesson().stage, Stage::Verify, "five presses leave the step in its drill");
}

#[doc = "Eight presses of the step's key meet the drill count and open the round."]
#[test]
fn eight_presses_of_the_step_key_meet_the_drill_count() {
    let held = drilled_far();
    assert_eq!(
        held.lesson().stage,
        Stage::Game,
        "eight presses meet the drill count and open the round"
    );
}

#[doc = "A press of a key the lesson never names holds the step."]
#[test]
fn a_press_of_a_key_the_lesson_never_names_holds_the_step() {
    let mut held = playing();
    held.press(Key::A);
    assert_eq!(held.lesson().stage, Stage::Teach, "a wrong press holds the step");
    assert_eq!(held.lesson().step, 1, "a wrong press does not open the next step");
}

#[doc = "A press of the step's key walks the lesson on twice."]
#[test]
fn a_press_of_the_step_key_walks_the_lesson_on_twice() {
    let mut held = playing();
    let key = held.lesson().key();
    held.press(key);
    held.press(key);
    assert_eq!(held.lesson().stage, Stage::Check, "two presses walk the step two stages on");
}
