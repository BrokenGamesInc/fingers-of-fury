use super::Shown;
use super::coach::sentence;
use crate::art::{HERO, KICK, stamp};
use crate::bosses::BOSSES;
use crate::canvas::{Canvas, area};
use crate::icons::STAR;
use crate::palette::{BAD, CAP, DIM, GOLD, INK};
use crate::text::{pen, spelled};
use game_core::{Item, Past, new_keys, text};

const FIRST: f32 = 50.0;
const STEP: f32 = 11.5;

pub(super) fn title(canvas: &mut Canvas, shown: &Shown, picked: Item) {
    canvas.centred(text("title"), pen(3.0, BAD).at(1.0, 13.0));
    canvas.centred(text("title"), pen(3.0, GOLD).at(0.0, 12.0));
    duel(canvas, shown.feel.clock);
    for item in Item::ALL {
        line(canvas, shown, (item, item == picked));
    }
    canvas.centred(&about(shown, picked), pen(1.0, INK).at(0.0, 153.0));
    canvas.centred(text("move"), pen(1.0, DIM).at(0.0, 169.0));
}

fn duel(canvas: &mut Canvas, clock: u32) {
    let kicks = (clock / 700) % 3 == 2;
    canvas.art(if kicks { &KICK } else { &HERO }, stamp(16.0, 76.0, 4.0));
    if let Some(boss) = BOSSES.first() {
        canvas.art(boss, stamp(256.0, 76.0, 3.5).facing_left(true));
    }
}

fn line(canvas: &mut Canvas, shown: &Shown, (item, picked): (Item, bool)) {
    let place = u8::try_from(item.number()).unwrap_or(0);
    let y = f32::from(place).mul_add(STEP, FIRST);
    if picked {
        canvas.rect(area(84.0, y - 2.0, (152.0, 11.0)), CAP);
        canvas.dyed((&STAR, "y"), stamp(89.0, y, 1.0));
    }
    let ink = if picked { GOLD } else { INK };
    canvas.centred(&name(shown, item), pen(1.0, ink).at(0.0, y));
}

fn name(shown: &Shown, item: Item) -> String {
    let name = text(&format!("item{}", item.number()));
    let state = |on: bool| format!("{name} {}", text(if on { "on" } else { "off" }));
    match item {
        Item::Go if shown.game.fresh() => text("start").to_owned(),
        Item::Sound => state(!shown.feel.quiet.muted),
        Item::Screen => state(shown.feel.wide),
        _ => name.to_owned(),
    }
}

fn about(shown: &Shown, item: Item) -> String {
    let past = shown.game.past();
    match item {
        Item::Go => next(shown),
        Item::Levels => won(past),
        Item::Training => hardest(past),
        Item::Sound | Item::Screen => text("feel").to_owned(),
        _ => text(&format!("about{}", item.number())).to_owned(),
    }
}

fn hardest(past: &Past) -> String {
    let found = past.habits.findings();
    found.first().map_or_else(|| text("about3").to_owned(), |held| sentence(held.trouble))
}

fn won(past: &Past) -> String {
    let (won, all) = past.total();
    format!("{}   {} {won}/{all}", text("about2"), text("stars"))
}

fn next(shown: &Shown) -> String {
    let (game, past) = (&shown.game, shown.game.past());
    if game.fresh() {
        return text("begin").to_owned();
    }
    let level = past.suggested(game.cabinet());
    let name = text(&format!("game{}", game.cabinet().number()));
    format!("{} {}   {}   {name}", text("level"), level + 1, spelled(new_keys(level)))
}

#[doc = "Asks whether to start as a new player, with going back picked first."]
pub(super) fn renew(canvas: &mut Canvas, sure: bool) {
    canvas.centred(text("renew0"), pen(1.5, GOLD).at(0.0, 40.0));
    canvas.centred(text("renew1"), pen(1.0, INK).at(0.0, 62.0));
    canvas.rect(area(84.0, if sure { 105.0 } else { 87.0 }, (152.0, 13.0)), CAP);
    for (name, y, picked) in [("renew2", 90.0, !sure), ("renew3", 108.0, sure)] {
        canvas.centred(text(name), pen(1.0, if picked { GOLD } else { INK }).at(0.0, y));
    }
    canvas.centred(text("move"), pen(1.0, DIM).at(0.0, 169.0));
}

pub(super) fn credits(canvas: &mut Canvas) {
    canvas.centred(text("title"), pen(3.0, GOLD).at(0.0, 20.0));
    for (number, y) in (0..4).zip([66.0, 80.0, 94.0, 108.0]) {
        canvas.centred(text(&format!("credit{number}")), pen(1.0, INK).at(0.0, y));
    }
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}
