#![doc = "Tests for the results page and the shut rows of a page: a shut row never moves the game."]

use crate::loop_run_tests::screen;
use crate::pages::Page;
use crate::walk::{click, shown_of};
use game_core::{Key, LessonId};

#[doc = "A screen on the results page of a lesson that was not passed."]
fn failed() -> crate::loop_run::Screen {
    let mut held = screen();
    held.press(Key::N);
    held.page = Page::Results;
    held
}

#[doc = "The middle of the box a page gives one key."]
fn middle_of(held: &crate::loop_run::Screen, key: Key) -> Option<(f32, f32)> {
    let page = shown_of(held);
    let (spot, _) = page.touches.iter().find(|(_, one)| *one == key)?;
    Some((spot.across + spot.wide / 2.0, spot.high + spot.tall / 2.0))
}

#[test]
fn next_lesson_does_nothing_on_a_lesson_that_was_not_passed() {
    let mut held = failed();
    held.press(Key::N);
    assert!(matches!(held.page(), Page::Results), "the page stays");
    assert_eq!(held.lesson().id, LessonId::HomeKeys, "the lesson stays");
}

#[test]
fn a_click_on_the_shut_next_lesson_row_does_nothing() {
    let mut held = failed();
    let (across, high) = middle_of(&held, Key::N).unwrap_or_default();
    click(&mut held, across, high);
    assert!(matches!(held.page(), Page::Results), "the page stays");
    assert_eq!(held.lesson().id, LessonId::HomeKeys, "the lesson stays");
}

#[test]
fn play_again_opens_the_same_lesson() {
    let mut held = failed();
    held.press(Key::R);
    assert!(matches!(held.page(), Page::Play), "the lesson opens again");
}

#[test]
fn the_menu_key_leaves_the_results_page() {
    let mut held = failed();
    held.press(Key::M);
    assert!(matches!(held.page(), Page::Menu), "back on the menu");
}

#[test]
fn a_click_on_the_shut_continue_row_does_nothing() {
    let mut held = screen();
    let (across, high) = middle_of(&held, Key::C).unwrap_or_default();
    click(&mut held, across, high);
    assert!(matches!(held.page(), Page::Menu), "no save, so no lesson opens");
}
