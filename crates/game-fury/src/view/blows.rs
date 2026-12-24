use super::fight::{GROUND, MIDDLE, x_of};
use super::foes::{build, sprite};
use crate::art::{HERO, KICK, PUNCH, stamp};
use crate::canvas::{Canvas, area, part, whole};
use crate::palette::{GOLD, INK};
use crate::text::{pen, width};
use game_core::{Blow, Fight, Side, Technique, WORLD, finger_of, text};

const LUNGE_MS: u32 = 200;
const HOME: f32 = MIDDLE - 18.0;

pub(super) fn effects(canvas: &mut Canvas, fight: &Fight) {
    let next = usize::from(fight.wave == 0);
    let world = fight.keys_lesson().saturating_sub(next) / WORLD;
    for blow in &fight.blows {
        fallen(canvas, *blow, world);
        popup(canvas, *blow);
    }
}

pub(super) fn hero(canvas: &mut Canvas, fight: &Fight) {
    match fight.blows.last().filter(|blow| blow.age < LUNGE_MS) {
        Some(blow) => attack(canvas, *blow),
        None => canvas.art(&HERO, stamp(HOME, GROUND - 36.0, 3.0)),
    }
}

#[doc = "Pointing and middle fingers punch, ring and little fingers kick."]
fn kicks(blow: Blow) -> bool {
    blow.key.is_none_or(|key| matches!(finger_of(key), 0 | 1 | 6 | 7))
}

fn attack(canvas: &mut Canvas, blow: Blow) {
    let target = x_of(blow.side, blow.closeness);
    let back: f32 = if blow.side == Side::Left { 24.0 } else { -24.0 };
    let reach = 1.0 - part(blow.age, LUNGE_MS);
    let x = (target + back - MIDDLE).mul_add(reach, HOME);
    let (pose, lift) = if kicks(blow) { (&KICK, 10.0_f32) } else { (&PUNCH, 0.0) };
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
    let to = stamp(x, y, build(blow.kind).0);
    canvas.art(sprite(blow.kind, world), to.facing_left(away < 0.0));
}

fn flight(blow: Blow, away: f32) -> (f32, f32) {
    let age = whole(blow.age);
    let (_, half, tall) = build(blow.kind);
    let x = away.mul_add(age * 0.25, x_of(blow.side, blow.closeness) - half);
    let rise = age.mul_add(-0.3, age * age * 0.0004);
    (x, GROUND - tall + rise)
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
    named(canvas, blow);
}

fn named(canvas: &mut Canvas, blow: Blow) {
    let name = match blow.technique {
        Some(Technique::Sweep) => text("sweep"),
        Some(Technique::Twin) => text("twin"),
        None => return,
    };
    canvas.centred(name, pen(1.5, GOLD).at(0.0, 52.0));
}
