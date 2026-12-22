#![doc = "How one key or mouse press walks the screen from one page to the next."]

use crate::frames::Page;
use crate::hud::{credits_page, levels_page, menu_page, options_page, results_page};
use crate::loop_run::Screen;
use crate::menu::{Opens, item_of, opens_of};
use crate::pages::{self, Page as Where};
use crate::play::play_page;
use crate::tap::{Tap, tap_of};
use game_core::{Key, LessonId, key_of_byte, on};
use game_save::write;

#[doc = "A press of a key on the menu page."]
pub(crate) fn menu(held: &mut Screen, key: Key) {
    let Some(item) = item_of(key) else { return };
    match opens_of(item, held.best.found) {
        Opens::Saved => open(held, held.best.lesson),
        Opens::Fresh => open(held, LessonId::HomeKeys),
        Opens::Quit => held.quit = true,
        other => held.page = page_of(other).unwrap_or(held.page),
    }
}

#[doc = "The page one item of the menu opens, or none for an item that opens a lesson or nothing."]
#[must_use]
const fn page_of(opens: Opens) -> Option<Where> {
    match opens {
        Opens::Levels => Some(Where::Levels),
        Opens::Options => Some(Where::Options),
        Opens::Credits => Some(Where::Credits),
        _ => None,
    }
}

#[doc = "A press of a key on the levels page."]
pub(crate) fn levels(held: &mut Screen, key: Key) {
    match pages::level_of_key(key) {
        Some(id) => open(held, id),
        None => back(held, key),
    }
}

#[doc = "A press of a key on the options page."]
pub(crate) fn options(held: &mut Screen, key: Key) {
    match pages::setting_of_key(key) {
        Some(name) => turn(held, name),
        None => back(held, key),
    }
}

#[doc = "Walks the page back to the menu when the key is the way back."]
pub(crate) fn back(held: &mut Screen, key: Key) {
    if pages::back_of(key) {
        held.page = Where::Menu;
    }
}

#[doc = "Turns one setting of the options page, resizing the window when the size turns."]
fn turn(held: &mut Screen, name: &str) {
    held.held = held.held.turned(name);
    if name == "WINDOW" {
        resize_to(held);
    }
}

#[doc = "A press of a key on the play page."]
pub(crate) fn play(held: &mut Screen, key: Key) {
    let before = held.lesson.run;
    held.lesson.tap(key);
    held.tap = tap_of(before, held.lesson.run);
    if held.lesson.done() {
        kept(held);
        held.page = Where::Results;
    }
}

#[doc = "A press of a key on the results page."]
pub(crate) fn results(held: &mut Screen, key: Key) {
    match (key, held.lesson.moved_on()) {
        (Key::N, Some(next)) => open(held, next.id),
        (Key::R, _) => open(held, held.lesson.id),
        _ => back(held, key),
    }
}

#[doc = "The way back one press of the escape key takes: any page but the menu goes to the menu."]
pub(crate) const fn escape(held: &mut Screen) {
    held.page = Where::Menu;
}

#[doc = "Opens one lesson on the play page, on its first step."]
pub(crate) const fn open(held: &mut Screen, id: LessonId) {
    held.lesson = on(id);
    held.tap = Tap::Quiet;
    held.page = Where::Play;
}

#[doc = "Keeps the best score a save reached when the lesson just played passed it."]
fn kept(held: &mut Screen) {
    if !held.lesson.passed() {
        return;
    }
    held.best = held.best.kept(held.lesson.id, held.lesson.run.best_streak());
    write(game_save::path(), held.best).ok();
}

#[doc = "Resizes the window to the size one place of the window setting holds."]
pub(crate) fn resize_to(held: &Screen) {
    let (wide, tall) = held.held.size_at();
    miniquad::window::set_window_size(wide.into(), tall.into());
}

#[doc = "The page the screen shows, rebuilt from what it holds."]
#[must_use]
pub(crate) fn shown_of(screen: &Screen) -> Page {
    crate::scene::staged(page_for(screen))
}

#[doc = "The page the screen shows, without its scenery."]
#[must_use]
fn page_for(screen: &Screen) -> Page {
    match screen.page {
        Where::Menu => menu_page(screen.best),
        Where::Levels => levels_page(screen.best),
        Where::Options => options_page(&screen.held),
        Where::Credits => credits_page(),
        Where::Results => results_page(&screen.lesson),
        Where::Play => play_page(&screen.lesson, screen.tap),
    }
}

#[doc = "One press of the mouse, on the page the screen shows."]
pub(crate) fn click(held: &mut Screen, x: f32, y: f32) {
    if let Some(key) = shown_of(held).touched(x, y) {
        held.press(key);
    }
}

#[doc = "One press of a key the byte one key code stood for."]
pub(crate) fn tapped(held: &mut Screen, pressed: Option<u8>) {
    if let Some(key) = key_of_byte(pressed.unwrap_or_default()) {
        held.press(key);
    }
}
