use crate::{Table, look};
use cucumber::{given, then, when};
use game_core::{Game, Key, Past, Scene, lesson_count};

#[given("a player on the main menu")]
fn on_the_title(table: &mut Table) {
    table.game = Game::returning(11, Past::default());
}

#[when("the player moves to the last level")]
fn last_level(table: &mut Table) {
    (0..lesson_count()).for_each(|_| {
        table.game.press(Key::Move(1));
    });
}

#[then("the player is on the last level")]
fn on_the_last_level(table: &mut Table) {
    let last = lesson_count() - 1;
    let there = matches!(look(table).scene(), Scene::Fight(held) if held.keys_lesson() == last);
    assert!(there, "not on the last level: {:?}", look(table).scene());
}

#[then("the main menu is showing")]
fn title(table: &mut Table) {
    assert!(matches!(look(table).scene(), Scene::Title(_)), "not on the main menu");
}

#[then("the training page has nothing to say yet")]
fn nothing_yet(table: &mut Table) {
    let quiet = matches!(look(table).scene(), Scene::Coach(held) if held.findings.is_empty());
    assert!(quiet, "the training page judged a player who never typed");
}
