#![doc = "Tests for the screen the front end runs: the menu, the lessons and the lesson itself."]

use crate::loop_run::Screen;
use crate::pages::Page;
use game_core::{Key, LessonId};
use game_save::Progress;

#[doc = "The screen the front end opens."]
pub(crate) fn screen() -> Screen {
    Screen::new()
}

#[doc = "A screen that holds a saved run, so a test can open a lesson."]
pub(crate) fn saved() -> Screen {
    Screen::with_save(Progress { found: true, lesson: LessonId::TopRow, score: 7 })
}

#[doc = "A screen that has opened the home row lesson."]
pub(crate) fn playing() -> Screen {
    let mut held = screen();
    held.press(Key::L);
    held.press(Key::H);
    held
}

#[doc = "A fresh screen opens on the menu page."]
#[test]
fn a_fresh_screen_opens_on_the_menu_page() {
    let held = screen();
    assert!(matches!(held.page(), Page::Menu), "a fresh screen opens on the menu page");
}

#[doc = "The menu page walks to the levels page on one press."]
#[test]
fn the_menu_page_walks_to_the_levels_page_on_one_press() {
    let mut held = screen();
    held.press(Key::L);
    assert!(matches!(held.page(), Page::Levels), "the menu walks to the levels on one press");
}

#[doc = "The lessons page walks to the play page on one press."]
#[test]
fn the_lessons_page_walks_to_the_play_page_on_one_press() {
    let mut held = screen();
    held.press(Key::L);
    held.press(Key::H);
    assert!(matches!(held.page(), Page::Play), "the levels walk to the play on one press");
}

#[doc = "A fresh screen holds the board the lesson draws on."]
#[test]
fn a_fresh_screen_holds_a_full_wall() {
    let held = playing();
    let wall = crate::view::view_of(held.lesson()).wall;
    assert_eq!(crate::view::stood(wall), [true; 7], "a fresh screen holds a full wall");
}

#[doc = "The options page turns each of its two settings on one press."]
#[test]
fn the_options_page_turns_each_of_its_two_settings_on_one_press() {
    let mut held = screen();
    held.press(Key::O);
    held.press(Key::K);
    assert!(held.held.dvorak(), "one press of the layout key turns on Dvorak");
    held.press(Key::K);
    assert!(!held.held.dvorak(), "a second press turns it back to QWERTY");
    assert!(matches!(held.page(), Page::Options), "turning a setting stays on the options page");
}

#[doc = "The options page walks back to the menu on its back key."]
#[test]
fn the_options_page_walks_back_to_the_menu_on_one_press() {
    let mut held = screen();
    held.press(Key::O);
    held.press(Key::M);
    assert!(matches!(held.page(), Page::Menu), "the back key leaves the options page");
}

#[doc = "The credits page walks back to the menu on one press."]
#[test]
fn the_credits_page_walks_back_to_the_menu_on_one_press() {
    let mut held = screen();
    held.press(Key::R);
    held.press(Key::M);
    assert!(matches!(held.page(), Page::Menu), "the credits walk back to the menu");
}

#[doc = "A press of a key the menu never names holds the menu page and leaves it open."]
#[test]
fn a_press_of_a_key_the_menu_never_names_holds_the_menu_page() {
    let mut held = screen();
    held.press(Key::Z);
    assert!(matches!(held.page(), Page::Menu), "a key the menu never names holds the menu");
    assert!(!held.quit, "a key the menu never names does not close the window");
}

#[doc = "The levels page walks back to the menu on one press."]
#[test]
fn the_levels_page_walks_back_to_the_menu_on_one_press() {
    let mut held = screen();
    held.press(Key::L);
    held.press(Key::M);
    assert!(matches!(held.page(), Page::Menu), "the levels walk back to the menu");
}

#[doc = "The menu's new game item opens the first lesson."]
#[test]
fn the_menus_new_game_item_opens_the_first_lesson() {
    let mut held = screen();
    held.press(Key::N);
    assert!(matches!(held.page(), Page::Play), "new game opens the play page");
    assert_eq!(held.lesson().id, LessonId::HomeKeys, "new game opens the home row lesson");
}

#[doc = "The menu page leaves continue alone while no save was found."]
#[test]
fn the_menu_page_leaves_continue_alone_while_no_save_was_found() {
    let mut held = screen();
    held.press(Key::C);
    assert!(matches!(held.page(), Page::Menu), "continue holds the menu while no save was found");
}

#[doc = "The menu's continue item opens the saved lesson when a save was found."]
#[test]
fn the_menus_continue_item_opens_the_saved_lesson_when_a_save_was_found() {
    let mut held = saved();
    held.press(Key::C);
    assert!(matches!(held.page(), Page::Play), "continue opens the saved lesson");
    assert_eq!(held.lesson().step, 1, "the saved lesson opens on its first step");
}

#[doc = "The screen holds the save it opened on, so the menu can offer to continue."]
#[test]
fn the_screen_holds_the_save_it_opened_on() {
    let held = saved();
    assert!(held.best.found, "a screen holding a save says one was found");
}
