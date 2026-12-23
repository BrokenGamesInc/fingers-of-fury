use super::Feel;
use super::board::{colour_of, hands};
use crate::art::{NINJA, stamp};
use crate::canvas::{Area, Canvas, TALL, WIDE, area, part, whole};
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, INK};
use crate::text::{pen, width};
use game_core::{FOCUS, Fight, Foe, Mode, Side, Strike, finger_of, text};

const GROUND: f32 = 138.0;
const HERO_X: f32 = 148.0;
const FOE: Colour = [0.55, 0.12, 0.16, 1.0];

pub(super) fn fight(canvas: &mut Canvas, fight: &Fight, feel: Feel) {
    canvas.rect(area(0.0, GROUND, (WIDE, 2.0)), DIM);
    for foe in fight.foes.iter().rev() {
        attacker(canvas, fight, foe);
    }
    hero(canvas, fight.strike);
    hud(canvas, fight);
    hint(canvas, fight);
    edges(canvas, feel);
}

fn x_of(side: Side, closeness: u32) -> f32 {
    let near = part(closeness, 1000);
    match side {
        Side::Left => 148.0_f32.mul_add(near, -16.0),
        Side::Right => (164.0 - 320.0_f32).mul_add(near, 320.0),
    }
}

fn attacker(canvas: &mut Canvas, fight: &Fight, foe: &Foe) {
    let x = x_of(foe.side, foe.closeness());
    let step = if (foe.age / 120).is_multiple_of(2) { 0.0 } else { 1.0 };
    canvas.art(&NINJA, stamp(x, GROUND - 24.0 - step, 2.0));
    canvas.rect(area(x + 4.0, GROUND - 14.0, (16.0, 3.0)), FOE);
    let first = fight.nearest().is_some_and(|near| near.number == foe.number);
    label(canvas, foe, (x + 12.0, first));
}

fn label(canvas: &mut Canvas, foe: &Foe, at: (f32, bool)) {
    let word: String = foe.word.iter().map(|key| char::from(*key)).collect();
    let row = f32::from(u8::try_from(foe.number % 3).unwrap_or(0));
    let wide = width(&word, 2.0);
    let (x, y) = (label_left(at.0, wide), row.mul_add(-19.0, GROUND - 46.0));
    frame(canvas, area(x - 4.0, y - 3.0, (wide + 8.0, 19.0)), at.1);
    letters(canvas, foe, (x, y));
}

pub(crate) fn label_left(centre: f32, wide: f32) -> f32 {
    (centre - wide / 2.0).clamp(4.0, WIDE - 4.0 - wide)
}

fn frame(canvas: &mut Canvas, at: Area, first: bool) {
    canvas.rect(at, if first { GOLD } else { DIM });
    canvas.rect(area(at.x + 1.0, at.y + 1.0, (at.wide - 2.0, at.tall - 2.0)), CAP);
}

fn letters(canvas: &mut Canvas, foe: &Foe, mut at: (f32, f32)) {
    for (index, key) in foe.word.iter().enumerate() {
        let colour = if index < foe.done { DIM } else { INK };
        canvas.text(&char::from(*key).to_string(), pen(2.0, colour).at(at.0, at.1));
        at.0 += 12.0;
    }
}

fn hero(canvas: &mut Canvas, strike: Option<Strike>) {
    canvas.art(&NINJA, stamp(HERO_X, GROUND - 36.0, 3.0));
    let Some(strike) = strike.filter(|strike| strike.age < 180) else { return };
    let target = x_of(strike.side, strike.closeness) + 12.0;
    streak(canvas, strike.side, target);
    sparks(canvas, target, whole(strike.age) / 6.0);
}

fn streak(canvas: &mut Canvas, side: Side, target: f32) {
    let fist = if side == Side::Left { HERO_X - 2.0 } else { HERO_X + 26.0 };
    let (from, long) = (fist.min(target), (fist - target).abs());
    canvas.rect(area(from, GROUND - 18.0, (long, 3.0)), INK);
}

fn sparks(canvas: &mut Canvas, x: f32, reach: f32) {
    for (dx, dy) in [(-1.0, -0.4), (1.0, -0.4), (-0.6, 0.6), (0.6, 0.6), (0.0, -1.0), (0.3, -0.8)] {
        let at = area(reach.mul_add(dx, x), reach.mul_add(dy, GROUND - 14.0), (3.0, 3.0));
        canvas.rect(at, GOLD);
    }
}

fn hud(canvas: &mut Canvas, fight: &Fight) {
    let score = format!("{} {}", text("score"), fight.record.score);
    canvas.text(&score, pen(1.5, INK).at(6.0, 6.0));
    let combo = format!("{} {}  X{}", text("combo"), fight.record.tally.combo, fight.multiplier());
    canvas.centred(&combo, pen(1.0, GOLD).at(0.0, 20.0));
    footer(canvas, fight.mode);
    if fight.mode == Mode::Real {
        health(canvas, fight);
    }
}

fn footer(canvas: &mut Canvas, mode: Mode) {
    let title = if mode == Mode::Spar { text("practice") } else { text("real") };
    canvas.centred(title, pen(1.0, DIM).at(0.0, 169.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn health(canvas: &mut Canvas, fight: &Fight) {
    for (at, x) in (0_u32..).zip([282.0, 294.0, 306.0]) {
        canvas.rect(area(x, 6.0, (8.0, 8.0)), if at < fight.record.lives { BAD } else { CAP });
    }
    canvas.text(text("focus"), pen(1.0, DIM).at(224.0, 20.0));
    canvas.rect(area(258.0, 20.0, (56.0, 6.0)), CAP);
    canvas.rect(area(258.0, 20.0, (56.0 * part(fight.record.focus, FOCUS), 6.0)), GOLD);
}

fn hint(canvas: &mut Canvas, fight: &Fight) {
    let Some(key) = fight.nearest().and_then(Foe::wants).filter(|_| fight.hinted()) else { return };
    let finger = finger_of(key);
    let name = text(&format!("finger{finger}"));
    canvas.centred(name, pen(1.0, colour_of(finger)).at(0.0, 32.0));
    hands(canvas, &[finger], stamp(123.0, TALL - 39.0, 0.35));
}

fn edges(canvas: &mut Canvas, feel: Feel) {
    if feel.flash > 0 {
        canvas.rect(area(0.0, 0.0, (WIDE, 3.0)), BAD);
        canvas.rect(area(0.0, TALL - 3.0, (WIDE, 3.0)), BAD);
    }
}
