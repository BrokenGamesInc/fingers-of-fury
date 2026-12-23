use super::fight::{GROUND, MIDDLE, x_of};
use super::foes::sprite;
use crate::art::{HERO, KICK, PUNCH, stamp};
use crate::canvas::{Canvas, area, part, whole};
use crate::palette::{GOLD, INK};
use crate::text::{pen, width};
use game_core::{Blow, Fight, Side, WORLD, text};

const LUNGE_MS: u32 = 200;
const HOME: f32 = MIDDLE - 18.0;

pub(super) fn effects(canvas: &mut Canvas, fight: &Fight) {
    for blow in &fight.blows {
        fallen(canvas, *blow, fight.keys_lesson() / WORLD);
        popup(canvas, *blow);
    }
}

pub(super) fn hero(canvas: &mut Canvas, fight: &Fight) {
    match fight.blows.last().filter(|blow| blow.age < LUNGE_MS) {
        Some(blow) => attack(canvas, *blow, fight.record.tally.right),
        None => canvas.art(&HERO, stamp(HOME, GROUND - 36.0, 3.0)),
    }
}

fn attack(canvas: &mut Canvas, blow: Blow, turn: u32) {
    let target = x_of(blow.side, blow.closeness);
    let back: f32 = if blow.side == Side::Left { 24.0 } else { -24.0 };
    let reach = 1.0 - part(blow.age, LUNGE_MS);
    let x = (target + back - MIDDLE).mul_add(reach, HOME);
    let (pose, lift) = if turn.is_multiple_of(3) { (&KICK, 10.0_f32) } else { (&PUNCH, 0.0) };
    let to = stamp(x, lift.mul_add(-reach, GROUND - 36.0), 3.0);
    canvas.art(pose, to.facing_left(blow.side == Side::Left));
    sparks(canvas, target, whole(blow.age) / 8.0);
}

fn sparks(canvas: &mut Canvas, x: f32, reach: f32) {
    for (dx, dy) in [(-1.0, -0.4), (1.0, -0.4), (-0.6, 0.6), (0.6, 0.6), (0.0, -1.0), (0.3, -0.8)] {
        let at = area(reach.mul_add(dx, x), reach.mul_add(dy, GROUND - 14.0), (3.0, 3.0));
        canvas.rect(at, GOLD);
    }
}

fn fallen(canvas: &mut Canvas, blow: Blow, world: usize) {
    if !blow.down {
        return;
    }
    let away: f32 = if blow.side == Side::Left { -1.0 } else { 1.0 };
    let (x, y) = flight(blow, away);
    canvas.art(sprite(blow.kind, world), stamp(x, y, 2.0).facing_left(away < 0.0));
}

fn flight(blow: Blow, away: f32) -> (f32, f32) {
    let age = whole(blow.age);
    let x = away.mul_add(age * 0.25, x_of(blow.side, blow.closeness) - 12.0);
    let rise = age.mul_add(-0.3, age * age * 0.0004);
    (x, GROUND - 24.0 + rise)
}

fn popup(canvas: &mut Canvas, blow: Blow) {
    if blow.points == 0 || !blow.down {
        return;
    }
    let points = format!("+{}", blow.points);
    let x = x_of(blow.side, blow.closeness).clamp(24.0, 296.0) - width(&points, 1.0) / 2.0;
    let y = whole(blow.age).mul_add(-0.04, GROUND - 58.0);
    canvas.text(&points, pen(1.0, INK).at(x, y));
    praise(canvas, blow, (x, y));
}

fn praise(canvas: &mut Canvas, blow: Blow, (x, y): (f32, f32)) {
    if blow.closeness >= 750 {
        canvas.text(text("close"), pen(1.0, GOLD).at(x - 6.0, y - 10.0));
    }
}
