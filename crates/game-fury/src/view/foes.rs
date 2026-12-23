use super::fight::{GROUND, x_of};
use crate::art::{DODGER, GRUNT, GUARD, RUNNER, stamp};
use crate::bosses::BOSSES;
use crate::canvas::{Area, Canvas, WIDE, area, part};
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, INK};
use crate::text::{pen, width};
use game_core::{Fight, Foe, Kind, Side, WORLD};

const SHOWN: usize = 6;
const CLOSE_PANEL: Colour = [0.55, 0.4, 0.1, 1.0];

#[derive(Debug, Clone, Copy)]
struct Tag {
    centre: f32,
    top: f32,
    first: bool,
}

pub(super) fn foes(canvas: &mut Canvas, fight: &Fight) {
    let first = fight.nearest().map(|foe| foe.number);
    let mut order: Vec<&Foe> = fight.foes.iter().collect();
    order.sort_by_key(|foe| foe.closeness());
    for foe in order {
        body(canvas, foe, fight.keys_lesson() / WORLD);
        label(canvas, foe, tag(foe, first == Some(foe.number)));
    }
}

pub(super) fn sprite(kind: Kind, world: usize) -> &'static [&'static str] {
    match kind {
        Kind::Grunt => &GRUNT,
        Kind::Runner => &RUNNER,
        Kind::Guard => &GUARD,
        Kind::Dodger => &DODGER,
        Kind::Boss => BOSSES.get(world).map_or(&[], |boss| &boss[..]),
    }
}

fn body(canvas: &mut Canvas, foe: &Foe, world: usize) {
    let step = if (foe.age / 120).is_multiple_of(2) { 0.0 } else { 1.0 };
    let big = foe.kind == Kind::Boss;
    let (size, half, tall) = if big { (3.0, 24.0, 48.0) } else { (2.0, 12.0, 24.0) };
    let x = (x_of(foe.side(), foe.closeness()) - half).clamp(0.0, half.mul_add(-2.0, WIDE));
    let to = stamp(x, GROUND - tall - step, size).facing_left(foe.side() == Side::Right);
    canvas.art(sprite(foe.kind, world), to);
}

fn tag(foe: &Foe, first: bool) -> Tag {
    let row = f32::from(u8::try_from(foe.number % 3).unwrap_or(0));
    let top = row.mul_add(-19.0, GROUND - 46.0);
    let top = if foe.kind == Kind::Boss { 62.0 } else { top };
    Tag { centre: x_of(foe.side(), foe.closeness()), top, first }
}

pub(crate) fn label_left(centre: f32, wide: f32) -> f32 {
    (centre - wide / 2.0).clamp(4.0, WIDE - 4.0 - wide)
}

fn ahead(foe: &Foe) -> (&[u8], usize) {
    if foe.kind == Kind::Boss {
        let rest = foe.word.get(foe.done..).unwrap_or_default();
        return (rest.get(..SHOWN).unwrap_or(rest), 0);
    }
    (&foe.word, foe.done)
}

fn label(canvas: &mut Canvas, foe: &Foe, tag: Tag) {
    let (keys, done) = ahead(foe);
    let word: String = keys.iter().map(|key| char::from(*key)).collect();
    let wide = width(&word, 2.0);
    let left = label_left(tag.centre, wide);
    frame(canvas, area(left - 4.0, tag.top - 3.0, (wide + 8.0, 19.0)), (foe, tag.first));
    letters(canvas, &word, (left, tag.top, done));
    boss_bar(canvas, foe, area(left - 4.0, tag.top - 10.0, (wide + 8.0, 4.0)));
}

fn boss_bar(canvas: &mut Canvas, foe: &Foe, at: Area) {
    if foe.kind == Kind::Boss {
        health(canvas, foe, at);
    }
}

fn frame(canvas: &mut Canvas, at: Area, foe: (&Foe, bool)) {
    let close = foe.0.closeness() >= 750;
    canvas.rect(at, if foe.1 { GOLD } else { DIM });
    let inner = area(at.x + 1.0, at.y + 1.0, (at.wide - 2.0, at.tall - 2.0));
    canvas.rect(inner, if close { CLOSE_PANEL } else { CAP });
}

fn letters(canvas: &mut Canvas, word: &str, at: (f32, f32, usize)) {
    let (mut x, top, done) = at;
    for (index, key) in word.chars().enumerate() {
        let colour = if index < done { DIM } else { INK };
        canvas.text(&key.to_string(), pen(2.0, colour).at(x, top));
        x += 12.0;
    }
}

fn health(canvas: &mut Canvas, foe: &Foe, at: Area) {
    let count = |held: usize| u32::try_from(held).unwrap_or(0);
    let left = part(count(foe.word.len() - foe.done), count(foe.word.len()));
    canvas.rect(at, CAP);
    canvas.rect(area(at.x, at.y, (at.wide * left, at.tall)), BAD);
}
