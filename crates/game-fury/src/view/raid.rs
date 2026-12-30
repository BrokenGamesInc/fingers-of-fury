use super::Feel;
use super::tags::{Tag, placed, rect, tag};
use crate::art::{HERO, PUNCH, stamp};
use crate::canvas::{Area, Canvas, area, part, px, whole};
use crate::palette::{BAD, CAP, DIM, GOLD, INK};
use crate::raiders::{CROW, CROW_UP, HEAD, KITE, KITE_UP, LANTERN, ONI, SCALE, SHELTER, STAR};
use game_core::raid::{FEET, Flyer, LINE, Mood, Raid, Raider, Rank, SHELTERS};

const THROW_MS: u32 = 140;
const HAND: f32 = 134.0;

pub(super) fn raid(canvas: &mut Canvas, raid: &Raid, feel: Feel) {
    ground(canvas, raid);
    sky(canvas, raid, feel);
    hero(canvas, raid);
    star(canvas, raid);
    raid.bombs.iter().for_each(|bomb| fuse(canvas, bomb, feel));
    let taken = awake(canvas, raid);
    flying(canvas, raid, taken);
}

fn sky(canvas: &mut Canvas, raid: &Raid, feel: Feel) {
    let flap = raid.steps.is_multiple_of(2) == (feel.clock / 900).is_multiple_of(2);
    for held in raid.raiders.iter().rev() {
        body(canvas, held, flap);
    }
    if let Some(held) = &raid.lantern {
        canvas.art(&LANTERN, stamp(px(held.at.0) - 7.0, px(held.at.1) - 3.0, 1.2));
    }
}

fn ground(canvas: &mut Canvas, raid: &Raid) {
    canvas.rect(area(0.0, px(FEET), (320.0, 2.0)), DIM);
    for dash in 0_u8..20 {
        canvas.rect(area(f32::from(dash).mul_add(16.0, 4.0), px(LINE) + 7.0, (6.0, 1.0)), CAP);
    }
    for (x, hits) in SHELTERS.iter().zip(raid.shelters) {
        shelter(canvas, px(*x), hits);
    }
}

#[doc = "A shelter loses two rows from the top with each hit."]
fn shelter(canvas: &mut Canvas, x: f32, hits: u32) {
    let left = if hits == 0 { 0 } else { usize::try_from(hits * 2 + 2).unwrap_or(10) };
    let from = SHELTER.len().saturating_sub(left);
    let rows = SHELTER.get(from..).unwrap_or_default();
    let top = whole(4 - hits.min(4)).mul_add(4.0, px(FEET) - 20.0);
    canvas.art(rows, stamp(x - 14.0, top, 2.0));
}

fn body(canvas: &mut Canvas, held: &Raider, flap: bool) {
    let (x, y) = (px(held.at.0) - 7.2, px(held.at.1) - 6.0);
    canvas.art(sprite(held, flap), stamp(x, y, 1.2));
    if held.rank == Rank::Oni && held.hits > 1 {
        canvas.rect(area(x + 2.0, y - 2.0, (10.0, 1.0)), BAD);
    }
}

const fn sprite(held: &Raider, flap: bool) -> &'static [&'static str] {
    match (held.rank, flap) {
        (Rank::Kite, true) => &KITE_UP,
        (Rank::Kite, false) => &KITE,
        (Rank::Crow, true) => &CROW_UP,
        (Rank::Crow, false) => &CROW,
        (Rank::Oni, _) => &ONI,
        (Rank::Scale, _) => scale(held),
    }
}

const fn scale(held: &Raider) -> &'static [&'static str] {
    if held.home.0 == 0 { &HEAD } else { &SCALE }
}

#[doc = "Draws the prompts of the raiders and gives what they cover."]
fn awake(canvas: &mut Canvas, raid: &Raid) -> Vec<Area> {
    let awake = raid.raiders.iter().filter(|held| !held.code.is_empty());
    awake.map(|held| prompt(canvas, held, &raid.typed)).collect()
}

fn prompt(canvas: &mut Canvas, held: &Raider, typed: &[u8]) -> Area {
    let above = held.rank == Rank::Scale && held.home.0 % 2 == 1;
    let at = (px(held.at.0), px(held.at.1) + if above { -20.0 } else { 7.0 });
    let urgent = held.mood != Mood::Marching;
    tag(canvas, Tag { code: &held.code, typed, at, urgent });
    rect(&held.code, at)
}

fn flying(canvas: &mut Canvas, raid: &Raid, mut taken: Vec<Area>) {
    let bombs = raid.bombs.iter().map(|held| (held, true));
    let lantern = raid.lantern.iter().map(|held| (held, false));
    for (Flyer { at: (x, y), code }, urgent) in bombs.chain(lantern) {
        let at = placed(code, (px(*x), px(*y)), &taken);
        taken.push(rect(code, at));
        tag(canvas, Tag { code, typed: &raid.typed, at, urgent });
    }
}

fn fuse(canvas: &mut Canvas, bomb: &Flyer, feel: Feel) {
    let (x, y) = (px(bomb.at.0), px(bomb.at.1));
    let spark = if feel.lit(90) { GOLD } else { BAD };
    canvas.rect(area(x - 3.0, y - 2.0, (6.0, 5.0)), CAP);
    canvas.rect(area(x - 2.0, y - 3.0, (4.0, 7.0)), CAP);
    canvas.rect(area(x - 2.0, y - 1.0, (2.0, 2.0)), DIM);
    canvas.rect(area(x - 1.0, y - 6.0, (2.0, 3.0)), spark);
}

fn hero(canvas: &mut Canvas, raid: &Raid) {
    let pose = if raid.throw.is_some() { &PUNCH } else { &HERO };
    canvas.art(pose, stamp(px(raid.hero) - 9.0, px(FEET) - 18.0, 1.5));
}

#[doc = "The star on its way up, with a trail of two dots."]
fn star(canvas: &mut Canvas, raid: &Raid) {
    let Some(((to, up), age)) = raid.throw else { return };
    let (from, gone) = (px(raid.hero), part(age, THROW_MS));
    let spot = |on: f32| ((px(to) - from).mul_add(on, from), (px(up) - HAND).mul_add(on, HAND));
    for lag in [0.0, 0.12, 0.24] {
        dot(canvas, spot((gone - lag).max(0.0)));
    }
    let (x, y) = spot(gone);
    canvas.art(&STAR, stamp(x - 3.5, y - 3.0, 1.4));
}

fn dot(canvas: &mut Canvas, (x, y): (f32, f32)) {
    canvas.rect(area(x - 1.0, y - 1.0, (2.0, 2.0)), INK);
}
