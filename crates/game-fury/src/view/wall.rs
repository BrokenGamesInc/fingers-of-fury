use super::Feel;
use super::board::colour_of;
use super::tags::{code, wide};
use crate::art::{HERO, stamp};
use crate::canvas::{Area, Canvas, WIDE, area, part, px, whole};
use crate::icons::{BURN, FANG, GUARDIAN, LIFE, LONG, SLOW, SPLIT};
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, INK, NIGHT, shaded};
use game_core::finger_of;
use game_core::wall::{
    BRICK, Ball, Bricks, CLOSE_MS, COLUMNS, Drop, GROUND, Gift, Guard, STAFF, Wall,
};

const TONES: [Colour; 6] = [
    [0.93, 0.36, 0.36, 1.0],
    [0.96, 0.6, 0.28, 1.0],
    [0.95, 0.84, 0.38, 1.0],
    [0.4, 0.8, 0.5, 1.0],
    [0.36, 0.66, 0.95, 1.0],
    [0.7, 0.5, 0.92, 1.0],
];
const STONE: Colour = [0.62, 0.64, 0.72, 1.0];
const FLAME: Colour = [1.0, 0.55, 0.2, 1.0];
const LANE_TOP: f32 = 152.0;

pub(super) fn wall(canvas: &mut Canvas, wall: &Wall, feel: Feel) {
    canvas.rect(area(0.0, 38.0, (WIDE, 2.0)), DIM);
    let lit = feel.lit(200);
    let standing = wall.bricks.cells.iter().enumerate().filter(|(_, mark)| **mark != b'.');
    standing.for_each(|(place, mark)| brick(canvas, (place, *mark), lit));
    wall.guard.iter().for_each(|held| guard(canvas, held, feel.quiet.calm));
    lanes(canvas, wall);
    moving(canvas, wall);
}

fn moving(canvas: &mut Canvas, wall: &Wall) {
    marks(canvas, &wall.threats());
    for drop in &wall.drops {
        falling(canvas, *drop);
    }
    hero(canvas, wall);
    for held in &wall.balls {
        ball(canvas, held);
    }
}

fn brick(canvas: &mut Canvas, (place, mark): (usize, u8), lit: bool) {
    let (x, y) = Bricks::corner(place);
    let at = area(px(x) + 0.5, px(y) + 0.5, (px(BRICK.0) - 1.0, px(BRICK.1) - 1.0));
    match mark {
        b'*' => block(canvas, at, if lit { GOLD } else { BAD }),
        b'1' => block(canvas, at, TONES.get(place / COLUMNS % TONES.len()).copied().unwrap_or(INK)),
        _ => stone(canvas, at, mark),
    }
}

fn block(canvas: &mut Canvas, at: Area, colour: Colour) {
    canvas.rect(at, shaded(colour, 0.6));
    canvas.rect(area(at.x, at.y, (at.wide - 1.0, at.tall - 1.0)), shaded(colour, 1.3));
    canvas.rect(area(at.x + 1.0, at.y + 1.0, (at.wide - 2.0, at.tall - 2.0)), colour);
}

fn stone(canvas: &mut Canvas, at: Area, mark: u8) {
    block(canvas, at, STONE);
    for rivet in 0..mark.saturating_sub(b'1') {
        let x = f32::from(rivet).mul_add(4.0, at.x + 3.0);
        canvas.rect(area(x, at.y + 2.5, (2.0, 2.0)), NIGHT);
    }
}

fn guard(canvas: &mut Canvas, guard: &Guard, calm: bool) {
    let shake = if guard.since < 200 && !calm { 1.5 } else { 0.0 };
    let (x, y) = (px(guard.at.0), px(guard.at.1));
    canvas.art(&GUARDIAN, stamp(x - 24.0 + shake, y - 16.5, 3.0));
    canvas.rect(area(x - 24.0, y - 20.0, (48.0, 2.0)), CAP);
    canvas.rect(area(x - 24.0, y - 20.0, (48.0 * part(guard.hits, guard.most), 2.0)), BAD);
}

fn lanes(canvas: &mut Canvas, wall: &Wall) {
    let threats = wall.threats();
    let wide = WIDE / whole(u32::try_from(wall.lanes.codes.len()).unwrap_or(1).max(1));
    canvas.rect(area(0.0, px(GROUND), (WIDE, 1.0)), DIM);
    for ((lane, code), slot) in wall.lanes.codes.iter().enumerate().zip(0_u8..) {
        let left = threats.iter().find(|(held, ..)| *held == lane).map(|(_, _, ms)| *ms);
        let at = area(f32::from(slot).mul_add(wide, 1.0), LANE_TOP, (wide - 2.0, 15.0));
        lane_box(canvas, at, &Lane { code, done: done(wall, lane), left });
    }
}

fn done(wall: &Wall, lane: usize) -> usize {
    wall.lanes.typing.filter(|(held, _)| *held == lane).map_or(0, |(_, done)| done)
}

fn marks(canvas: &mut Canvas, threats: &[(usize, i32, u32)]) {
    for (_, x, ms) in threats {
        marker(canvas, px(*x), *ms);
    }
}

fn marker(canvas: &mut Canvas, x: f32, ms: u32) {
    let gap = whole(ms) / 60.0;
    let colour = if ms <= CLOSE_MS { GOLD } else { INK };
    canvas.rect(area(x - gap - 3.0, px(STAFF) + 1.0, (3.0, 1.0)), colour);
    canvas.rect(area(x + gap, px(STAFF) + 1.0, (3.0, 1.0)), colour);
    canvas.rect(area(x - 0.5, px(STAFF), (1.0, 3.0)), colour);
}

#[doc = "One lane as it is drawn: its code, the keys of it that are typed, and the time a ball leaves."]
struct Lane<'a> {
    code: &'a [u8],
    done: usize,
    left: Option<u32>,
}

impl Lane<'_> {
    #[doc = "The colours of the edge and of the inside."]
    fn colours(&self) -> (Colour, Colour) {
        let hue = colour_of(self.code.first().map_or(0, |key| finger_of(*key)));
        match self.left {
            Some(..=CLOSE_MS) => (GOLD, shaded(hue, 0.5)),
            Some(_) => (hue, shaded(hue, 0.5)),
            None => (shaded(hue, 0.35), NIGHT),
        }
    }
}

fn lane_box(canvas: &mut Canvas, at: Area, lane: &Lane<'_>) {
    let (edge, inside) = lane.colours();
    canvas.rect(at, edge);
    canvas.rect(area(at.x + 1.0, at.y + 1.0, (at.wide - 2.0, at.tall - 2.0)), inside);
    let rest = if lane.left.is_some() { INK } else { DIM };
    let colour = |key| if key < lane.done { GOLD } else { rest };
    let left = at.x + (at.wide - wide(lane.code)) / 2.0;
    code(canvas, (lane.code, colour), (left, at.y + 2.5));
}

const fn icon(gift: Gift) -> &'static [&'static str] {
    match gift {
        Gift::Long => &LONG,
        Gift::Split => &SPLIT,
        Gift::Slow => &SLOW,
        Gift::Burn => &BURN,
        Gift::Life => &LIFE,
        Gift::Fang => &FANG,
    }
}

fn falling(canvas: &mut Canvas, drop: Drop) {
    canvas.art(icon(drop.gift), stamp(px(drop.at.0) - 5.0, px(drop.at.1) - 5.0, 1.25));
}

fn hero(canvas: &mut Canvas, wall: &Wall) {
    let (x, half) = (px(wall.hero), px(wall.half()));
    canvas.art(&HERO, stamp(x - 9.0, px(GROUND) - 18.0, 1.5));
    canvas.rect(area(x - half, px(STAFF), (half * 2.0, 3.0)), FLAME);
    canvas.rect(area(x - half, px(STAFF), (half * 2.0, 1.0)), GOLD);
    for end in [x - half, x + half - 3.0] {
        canvas.rect(area(end, px(STAFF), (3.0, 3.0)), BAD);
    }
}

fn ball(canvas: &mut Canvas, ball: &Ball) {
    let (x, y) = (px(ball.at.0), px(ball.at.1));
    let (tail, colour) = if ball.burning > 0 { (FLAME, GOLD) } else { (DIM, INK) };
    for (ms, size) in [(60, 1.5), (40, 2.5), (20, 3.0)] {
        let (back, down) = (px(ball.speed.0 * ms), px(ball.speed.1 * ms));
        canvas.rect(area(x - back - size / 2.0, y - down - size / 2.0, (size, size)), tail);
    }
    canvas.rect(area(x - 2.5, y - 1.5, (5.0, 3.0)), colour);
    canvas.rect(area(x - 1.5, y - 2.5, (3.0, 5.0)), colour);
}
