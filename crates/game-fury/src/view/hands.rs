use crate::art::{Stamp, stamp};
use crate::canvas::{Area, Canvas, area};
use crate::palette::{CAP, Colour, DIM, GOLD, INK, LEFT, RIGHT, SKIN};
use crate::text::pen;
use game_core::{Hands, Placing, Side, text};

const FINGERS: [(f32, f32); 4] = [(0.0, 14.0), (13.0, 5.0), (26.0, 0.0), (39.0, 8.0)];
const LEFT_X: f32 = 82.0;
const RIGHT_X: f32 = 189.0;

const fn origin(side: Side) -> f32 {
    match side {
        Side::Left => LEFT_X - 21.0,
        Side::Right => RIGHT_X,
    }
}

const fn key_x(side: Side) -> f32 {
    match side {
        Side::Left => 94.5,
        Side::Right => 205.5,
    }
}

const fn colour_of(side: Side) -> Colour {
    match side {
        Side::Left => LEFT,
        Side::Right => RIGHT,
    }
}

fn prompt(placing: Placing) -> &'static str {
    match placing {
        Placing::Left => text("place_left"),
        Placing::Right => text("place_right"),
        Placing::Both => text("place_both"),
        Placing::Ready => text("place_ready"),
    }
}

const fn wants(placing: Placing, side: Side) -> bool {
    match placing {
        Placing::Left => matches!(side, Side::Left),
        Placing::Right => matches!(side, Side::Right),
        Placing::Both => true,
        Placing::Ready => false,
    }
}

pub(super) fn placement(canvas: &mut Canvas, hands: Hands) {
    words(canvas, hands.placing());
    for side in [Side::Left, Side::Right] {
        finger_and_key(canvas, hands, side);
    }
}

fn words(canvas: &mut Canvas, placing: Placing) {
    canvas.centred(prompt(placing), pen(1.5, GOLD).at(0.0, 12.0));
    canvas.centred(text("feel"), pen(1.0, DIM).at(0.0, 30.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn finger_and_key(canvas: &mut Canvas, hands: Hands, side: Side) {
    let lit = wants(hands.placing(), side) || hands.held(side);
    cap(canvas, side, hands.held(side));
    hand(canvas, Glove { side, lit }, stamp(origin(side), 74.0, 1.0));
}

fn cap(canvas: &mut Canvas, side: Side, down: bool) {
    let x = key_x(side);
    let y = if down { 52.0 } else { 48.0 };
    canvas.rect(area(x, y, (22.0, 22.0)), if down { colour_of(side) } else { CAP });
    letter(canvas, side, (x, y));
}

fn letter(canvas: &mut Canvas, side: Side, at: (f32, f32)) {
    let name = if side == Side::Left { text("left") } else { text("right") };
    canvas.text(name, pen(2.0, INK).at(at.0 + 6.0, at.1 + 3.0));
    canvas.rect(area(at.0 + 6.0, at.1 + 19.0, (10.0, 2.0)), INK);
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Glove {
    pub(super) side: Side,
    pub(super) lit: bool,
}

fn mirrored(side: Side, part: Area) -> Area {
    let x = match side {
        Side::Left => part.x,
        Side::Right => 72.0 - part.x - part.wide,
    };
    Area { x, ..part }
}

fn placed(part: Area, to: Stamp) -> Area {
    let x = part.x.mul_add(to.size, to.x);
    let y = part.y.mul_add(to.size, to.y);
    area(x, y, (part.wide * to.size, part.tall * to.size))
}

pub(super) fn hand(canvas: &mut Canvas, glove: Glove, to: Stamp) {
    palm(canvas, glove.side, to);
    for (at, (x, drop)) in FINGERS.into_iter().enumerate() {
        let colour = if glove.lit && at == 3 { colour_of(glove.side) } else { SKIN };
        let finger = area(x, drop, (11.0, 40.0 - drop));
        canvas.rect(placed(mirrored(glove.side, finger), to), colour);
    }
}

fn palm(canvas: &mut Canvas, side: Side, to: Stamp) {
    let palm = [area(0.0, 38.0, (50.0, 34.0)), area(50.0, 46.0, (10.0, 14.0))];
    let thumb = area(58.0, 34.0, (11.0, 22.0));
    for part in palm.into_iter().chain([thumb]) {
        canvas.rect(placed(mirrored(side, part), to), SKIN);
    }
}
