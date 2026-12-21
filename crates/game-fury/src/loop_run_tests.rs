#![doc = "Tests for the screen the front end runs: the menu, the lessons and the lesson itself."]

use crate::loop_run::{Page, Screen};
use game_core::{Key, Stage};

#[doc = "The screen the front end opens."]
fn screen() -> Screen {
    Screen::new()
}

#[doc = "A screen that has opened the home row lesson."]
fn playing() -> Screen {
    let mut held = screen();
    held.press(Key::S);
    held.press(Key::H);
    held
}

#[doc = "A screen that has had the same key pressed five times."]
fn drilled() -> Screen {
    let mut held = playing();
    let key = held.lesson().key();
    held.press(key);
    held.press(key);
    held.press(key);
    held.press(key);
    held.press(key);
    held
}

#[doc = "A fresh screen opens on the menu page."]
#[test]
fn a_fresh_screen_opens_on_the_menu_page() {
    let held = screen();
    assert!(matches!(held.page(), Page::Menu), "a fresh screen opens on the menu page");
}

#[doc = "The menu page walks to the lessons page on one press."]
#[test]
fn the_menu_page_walks_to_the_lessons_page_on_one_press() {
    let mut held = screen();
    held.press(Key::S);
    assert!(matches!(held.page(), Page::Lessons), "the menu walks to the lessons on one press");
}

#[doc = "The lessons page walks to the play page on one press."]
#[test]
fn the_lessons_page_walks_to_the_play_page_on_one_press() {
    let mut held = screen();
    held.press(Key::S);
    held.press(Key::H);
    assert!(matches!(held.page(), Page::Play), "the lessons walk to the play on one press");
}

#[doc = "A fresh screen opens on a fresh lesson."]
#[test]
fn a_fresh_screen_opens_on_a_fresh_lesson() {
    let held = playing();
    assert_eq!(held.lesson().step, 1, "a fresh screen opens on the first step");
    assert_eq!(held.lesson().stage, Stage::Teach, "a fresh screen opens on the teach stage");
}

#[doc = "A fresh screen holds the board the lesson draws on."]
#[test]
fn a_fresh_screen_holds_a_full_wall() {
    let held = playing();
    let wall = crate::view::view_of(held.lesson()).wall;
    assert_eq!(crate::view::stood(wall), [true; 7], "a fresh screen holds a full wall");
}

#[doc = "A key press walks the lesson from one stage to the next."]
#[test]
fn a_key_press_walks_the_lesson_on() {
    let mut held = screen();
    held.press(Key::S);
    held.press(Key::H);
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

#[doc = "A screen that has had the same key pressed eight times."]
fn drilled_far() -> Screen {
    let mut held = playing();
    let key = held.lesson().key();
    for _ in 0..8 {
        held.press(key);
    }
    held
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
    let mut held = screen();
    held.press(Key::S);
    held.press(Key::H);
    held.press(Key::A);
    assert_eq!(held.lesson().stage, Stage::Teach, "a wrong press holds the step");
    assert_eq!(held.lesson().step, 1, "a wrong press does not open the next step");
}

#[doc = "The menu page opens the saved lesson on one press."]
#[test]
fn the_menu_page_opens_the_saved_lesson_on_one_press() {
    let mut held = screen();
    held.press(Key::C);
    assert!(matches!(held.page(), Page::Play), "the menu opens the saved lesson");
    assert_eq!(held.lesson().step, 1, "the saved lesson opens on its first step");
}

#[doc = "A press of the step's key walks the lesson on twice."]
#[test]
fn a_press_of_the_step_key_walks_the_lesson_on_twice() {
    let mut held = screen();
    held.press(Key::S);
    held.press(Key::H);
    let key = held.lesson().key();
    held.press(key);
    held.press(key);
    assert_eq!(held.lesson().stage, Stage::Check, "two presses walk the step two stages on");
}
