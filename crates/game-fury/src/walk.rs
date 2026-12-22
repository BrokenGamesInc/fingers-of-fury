#![doc = "How one key or mouse press walks the screen from one page to the next."]

use crate::frames::{Page, credits_of, levels_of, menu_of, options_of, pixels_of_lines};
use crate::hud;
use crate::loop_run::Screen;
use crate::menu::{Opens, item_of, opens_of};
use crate::pages::{self, Page as Where};
use crate::save::write;
use crate::shapes::Spot;
use crate::spot::item_at;
use game_core::{Key, LessonId, key_of_byte, on};

#[doc = "A press of a key on the menu page."]
pub(crate) fn menu(held: &mut Screen, key: Key) {
    let item = item_of(key).unwrap_or("NONE");
    match opens_of(item, held.best.found) {
        Opens::Saved => open(held, held.best.lesson),
        Opens::Fresh => open(held, LessonId::HomeKeys),
        Opens::Levels | Opens::Options | Opens::Credits => held.page = walked_of(item),
        Opens::Quit | Opens::None => {}
    }
}

#[doc = "A press of a key on the levels page."]
pub(crate) fn levels(held: &mut Screen, key: Key) {
    match pages::level_of_key(key) {
        Some(id) => open(held, id),
        None if pages::back_of(key) => held.page = Where::Menu,
        None => {}
    }
}

#[doc = "A press of a key on the options page."]
pub(crate) fn options(held: &mut Screen, key: Key) {
    match pages::setting_of_key(key) {
        Some(name) => turn(held, name),
        None if pages::back_of(key) => held.page = Where::Menu,
        None => {}
    }
}

#[doc = "Turns one setting of the options page, resizing the window when the size turns."]
fn turn(held: &mut Screen, name: &str) {
    held.held = held.held.turned(name);
    if name == "WINDOW" {
        resize_to(held);
    }
}

#[doc = "A press of a key on the credits page."]
pub(crate) fn credits(held: &mut Screen, key: Key) {
    if pages::back_of(key) {
        held.page = Where::Menu;
    }
}

#[doc = "A press of a key on the play page."]
pub(crate) fn play(held: &mut Screen, key: Key) {
    held.lesson.tap(key);
    if held.lesson.done() {
        kept(held);
        held.page = Where::Menu;
    }
}

#[doc = "Opens one lesson on the play page, on its first step."]
pub(crate) const fn open(held: &mut Screen, id: LessonId) {
    held.lesson = on(id);
    held.page = Where::Play;
}

#[doc = "Keeps the best score a save reached when the lesson just played passed it."]
fn kept(held: &mut Screen) {
    if !held.lesson.passed() {
        return;
    }
    let score = held.lesson.run.best_streak();
    held.best.score = held.best.better(score);
    held.best.found = true;
    write(crate::save::path(), held.best).ok();
}

#[doc = "Resizes the window to the size one place of the window setting holds."]
pub(crate) fn resize_to(held: &mut Screen) {
    let (wide, tall) = held.held.size_at();
    miniquad::window::set_window_size(wide.into(), tall.into());
    held.wide = crate::window::cells_of(wide);
    held.tall = crate::window::cells_of(tall);
    held.board = None;
}

#[doc = "The page the screen shows, rebuilt from what it holds."]
pub(crate) fn shown_of(screen: &Screen) -> Page {
    let show = hud::show_of(screen.save());
    match screen.page {
        Where::Menu => menu_of(show),
        Where::Levels => levels_of(show),
        Where::Options => options_of(&screen.held),
        Where::Credits => credits_of(),
        Where::Play => Page::default(),
    }
}

#[doc = "The page one item of the menu walks the screen on to."]
fn walked_of(item: &str) -> Where {
    match item {
        "SELECT LEVEL" => Where::Levels,
        "OPTIONS" => Where::Options,
        _ => Where::Credits,
    }
}

#[doc = "The key one place of the screen's touch boxes stands for."]
pub(crate) fn key_at(screen: &Screen, at: usize) -> Key {
    match screen.page {
        Where::Menu => crate::menu::key_of_item(at).unwrap_or(Key::M),
        Where::Levels => pages::level_key(at),
        Where::Options => pages::setting_key(at),
        _ => Key::M,
    }
}

#[doc = "One press of the mouse, on the page the screen shows."]
pub(crate) fn click(held: &mut Screen, x: f32, y: f32) {
    let page = shown_of(held);
    if let Some(one) = item_at(&page.boxes, x, y) {
        let key = key_at(held, one);
        held.press(key);
    }
}

#[doc = "One press of a key the byte one key code stood for."]
pub(crate) fn tapped(held: &mut Screen, pressed: Option<u8>) {
    if let Some(key) = key_of_byte(pressed.unwrap_or_default()) {
        held.press(key);
    }
}

#[doc = "The texts the play page draws, as the pixels one frame puts down."]
#[must_use]
pub(crate) fn play_lines(screen: &Screen) -> Vec<Spot> {
    pixels_of_lines(&hud::play_lines(screen.lesson()))
}
