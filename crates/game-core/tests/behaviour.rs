#![forbid(unsafe_code)]
#![doc = "Runs the scenarios of the lessons."]

mod pages;
mod player;
mod slips;
mod training;

use cucumber::{World, given, then, when};
use game_core::{Cabinet, Game, Key, Scene};
use player::{Skill, fight_out};
use training::{answer, intro, prompt, rest};

#[derive(Debug, World)]
#[world(init = Self::fresh)]
struct Table {
    game: Game,
    right_before: u32,
    looks: u32,
}

impl Table {
    fn fresh() -> Self {
        Self { game: Game::new(11, 1), right_before: 0, looks: 0 }
    }
}

#[given("a new game")]
fn new_game(table: &mut Table) {
    table.game = Game::new(11, 1);
}

#[given("a sparring fight with a foe on the field")]
fn sparring(table: &mut Table) {
    table.game.press(Key::Space);
    intro(&mut table.game);
    answer(&mut table.game);
    table.game.press(Key::Space);
    while wanted(&table.game).is_none() {
        table.game.tick(20);
    }
}

fn wanted(game: &Game) -> Option<u8> {
    let Scene::Fight(fight) = game.scene() else { return None };
    fight.nearest()?.wants()
}

fn right(game: &Game) -> u32 {
    match game.scene() {
        Scene::Fight(fight) => fight.record.tally.right,
        _ => 0,
    }
}

#[when("the player presses a wrong key")]
fn wrong(table: &mut Table) {
    table.game.press(Key::Letter(b'0'));
    table.right_before = right(&table.game);
}

#[when("the player presses the key the foe wants")]
fn wanted_key(table: &mut Table) {
    let key = wanted(&table.game).unwrap_or_default();
    table.game.press(Key::Letter(key));
}

fn look(table: &mut Table) -> Game {
    table.looks += 1;
    table.game.clone()
}

#[then("the key counts")]
fn counts(table: &mut Table) {
    let before = table.right_before;
    assert_eq!(right(&look(table)), before + 1, "the right key was ignored");
}

#[when("the player presses space")]
fn space(table: &mut Table) {
    table.game.press(Key::Space);
}

#[when("the player presses tab")]
fn tab(table: &mut Table) {
    table.game.press(Key::Tab);
}

#[when(regex = "^the player presses (F|J)$")]
fn letter(table: &mut Table, key: char) {
    table.game.press(Key::Letter(u8::try_from(key).unwrap_or_default()));
}

#[when("the player presses escape")]
fn escape(table: &mut Table) {
    table.game.press(Key::Escape);
}

#[when("the player rests both fingers and tries each key")]
fn explained(table: &mut Table) {
    intro(&mut table.game);
}

#[when("the player holds both resting keys")]
fn holds(table: &mut Table) {
    table.game.press(Key::Letter(b'F'));
    table.game.press(Key::Letter(b'J'));
}

#[when("the player answers every prompt")]
fn answers(table: &mut Table) {
    answer(&mut table.game);
}

#[when("the player keeps pressing one key")]
fn one_key(table: &mut Table) {
    while prompt(&table.game).is_some() {
        table.game.press(Key::Letter(b'F'));
    }
    rest(&mut table.game);
}

#[when("a sharp player fights to the end")]
fn fights(table: &mut Table) {
    fight_out(&mut table.game, Skill { reaction: 250, slip: 0, patient: false });
    rest(&mut table.game);
}

#[when("the player does nothing until the run ends")]
fn beaten(table: &mut Table) {
    while matches!(table.game.scene(), Scene::Fight(_)) {
        table.game.tick(20);
    }
}

#[then("the keys are being explained")]
fn explaining(table: &mut Table) {
    assert!(matches!(look(table).scene(), Scene::Intro(_)), "not explaining");
}

#[then("the first key is being explained")]
fn first_key(table: &mut Table) {
    assert!(matches!(look(table).scene(), Scene::Intro(held) if held.key() == Some(b'F')), "stuck");
}

#[then("the keys are being tested")]
fn testing(table: &mut Table) {
    assert!(matches!(look(table).scene(), Scene::Quiz(_)), "not testing");
}

#[then("the player is sparring")]
fn is_sparring(table: &mut Table) {
    let mode = matches!(look(table).scene(), Scene::Fight(fight) if !fight.over());
    assert!(mode, "not sparring");
}

#[then("the player is in the arcade")]
fn fighting(table: &mut Table) {
    let real = matches!(look(table).scene(), Scene::Fight(fight) if fight.record.lives == 3);
    assert!(real, "not in the fight: {:?}", look(table).scene());
}

#[then("the mini game is showing")]
fn mini_game(table: &mut Table) {
    let wall = matches!(look(table).scene(), Scene::Arcade(held) if held.cabinet == Cabinet::Wall);
    assert!(wall, "not in the mini game: {:?}", look(table).scene());
}

#[then("the report is showing")]
fn report(table: &mut Table) {
    assert!(matches!(look(table).scene(), Scene::Report(_)), "not on the report");
}

#[then("the menu is showing")]
fn menu(table: &mut Table) {
    assert!(matches!(look(table).scene(), Scene::Menu), "not on the menu");
}

fn main() {
    futures::executor::block_on(Table::cucumber().fail_on_skipped().run_and_exit("features"));
}
