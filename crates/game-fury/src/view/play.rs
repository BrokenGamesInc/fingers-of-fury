use super::Feel;
use super::hands::{Glove, hand};
use super::screens::lane_key;
use crate::art::{NINJA, STAR, stamp};
use crate::canvas::{Canvas, WIDE, area, part, whole};
use crate::palette::{BAD, BRICKS, DIM, GOLD};
use crate::text::{pen, width};
use game_core::{Ball, Round, Side, text};

const LANES: [f32; 2] = [92.0, 228.0];
const TOP: f32 = 50.0;
const FLOOR: f32 = 115.0;
const HOME_X: f32 = 148.0;
const SPARKS: [(f32, f32); 5] = [(-1.0, -0.4), (1.0, -0.4), (-0.6, 0.8), (0.6, 0.8), (0.0, -1.0)];

pub(crate) const fn lane(side: Side) -> f32 {
    let [left, right] = LANES;
    match side {
        Side::Left => left,
        Side::Right => right,
    }
}

pub(super) fn round(canvas: &mut Canvas, round: Round, feel: Feel) {
    wall(canvas, round);
    header(canvas, round);
    lanes(canvas, round);
    ninja(canvas, round);
    star(canvas, round);
    flash(canvas, round, feel);
}

fn lanes(canvas: &mut Canvas, round: Round) {
    for side in [Side::Left, Side::Right] {
        let lit = round.hinted() && asked(round.ball()) == Some(side);
        lane_key(canvas, side, lit);
        hand(canvas, Glove { side, lit }, stamp(beside(side), 139.0, 0.35));
    }
}

const fn beside(side: Side) -> f32 {
    match side {
        Side::Left => 50.0,
        Side::Right => 245.0,
    }
}

const fn asked(ball: Ball) -> Option<Side> {
    match ball {
        Ball::Falling { side, .. } => Some(side),
        _ => None,
    }
}

fn wall(canvas: &mut Canvas, round: Round) {
    let flying = u16::from(matches!(round.ball(), Ball::Struck { .. }));
    for at in 0..left(round) + flying {
        let (x, y) = brick_at(round, at);
        let colour = BRICKS.get(usize::from(at / columns(round) % 2)).copied().unwrap_or(GOLD);
        canvas.rect(area(x, y, (wide(round) - 2.0, 8.0)), colour);
    }
}

const fn left(round: Round) -> u16 {
    round.target().saturating_sub(round.score().catches)
}

fn columns(round: Round) -> u16 {
    round.target().div_ceil(2).max(1)
}

fn wide(round: Round) -> f32 {
    280.0 / f32::from(columns(round))
}

fn brick_at(round: Round, at: u16) -> (f32, f32) {
    let x = f32::from(at % columns(round)).mul_add(wide(round), 20.0);
    let y = f32::from(at / columns(round)).mul_add(10.0, 24.0);
    (x, y)
}

fn struck_brick(round: Round) -> (f32, f32) {
    let (x, y) = brick_at(round, left(round));
    (x + wide(round) / 2.0, y + 4.0)
}

fn header(canvas: &mut Canvas, round: Round) {
    canvas.centred(text("catch"), pen(1.0, GOLD).at(0.0, 6.0));
    let count = format!("{} {}/{}", text("caught"), round.score().catches, round.target());
    let x = WIDE - 6.0 - width(&count, 1.0);
    canvas.text(&count, pen(1.0, DIM).at(x, 169.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn ninja(canvas: &mut Canvas, round: Round) {
    let x = match round.ball() {
        Ball::Struck { side, ms, .. } => dash(side, ms),
        _ => HOME_X,
    };
    canvas.art(&NINJA, stamp(x, FLOOR - 4.0, 2.0));
}

fn dash(side: Side, ms: u32) -> f32 {
    let out = (part(ms, Round::strike_ms()) * 4.0).min(1.0);
    (lane(side) - 12.0 - HOME_X).mul_add(out, HOME_X)
}

fn star_at(round: Round) -> Option<(f32, f32)> {
    match round.ball() {
        Ball::Falling { side, ms } | Ball::Spoiled { side, ms } => {
            Some((lane(side), height(round, ms)))
        }
        Ball::Struck { side, ms, from } => Some(rise(round, (lane(side), height(round, from)), ms)),
        Ball::Waiting { .. } => None,
    }
}

fn height(round: Round, ms: u32) -> f32 {
    (FLOOR - TOP).mul_add(part(ms, round.fall_ms()), TOP)
}

fn rise(round: Round, from: (f32, f32), ms: u32) -> (f32, f32) {
    let to = struck_brick(round);
    let done = part(ms, Round::strike_ms());
    ((to.0 - from.0).mul_add(done, from.0), (to.1 - from.1).mul_add(done, from.1))
}

fn star(canvas: &mut Canvas, round: Round) {
    let Some((x, y)) = star_at(round) else { return };
    canvas.art(&STAR, stamp(x - 10.5, y, 3.0));
    if matches!(round.ball(), Ball::Spoiled { .. }) {
        canvas.rect(area(x - 10.5, y + 9.0, (21.0, 3.0)), BAD);
    }
}

fn flash(canvas: &mut Canvas, round: Round, feel: Feel) {
    if feel.flash > 0 {
        canvas.rect(area(0.0, 0.0, (WIDE, 3.0)), BAD);
        canvas.rect(area(0.0, 177.0, (WIDE, 3.0)), BAD);
    }
    if feel.burst > 0 {
        let reach = whole(300_u32.saturating_sub(feel.burst)) / 10.0;
        burst(canvas, struck_brick(round), reach);
    }
}

fn burst(canvas: &mut Canvas, from: (f32, f32), reach: f32) {
    for (dx, dy) in SPARKS {
        let at = area(reach.mul_add(dx, from.0), reach.mul_add(dy, from.1), (3.0, 3.0));
        canvas.rect(at, GOLD);
    }
}
