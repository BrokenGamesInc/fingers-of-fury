use crate::art::Stamp;
use crate::canvas::{Area, Canvas, area};
use crate::palette::{CAP, Colour, DIM, FINGERS, INK, SKIN};
use crate::text::pen;
use game_core::finger_of;

const ROWS: [(&[u8], f32); 3] = [(b"QWERTYUIOP", 0.0), (b"ASDFGHJKL;", 4.0), (b"ZXCVBNM,./", 12.0)];
const DIGITS: [(f32, f32); 4] = [(0.0, 14.0), (13.0, 5.0), (26.0, 0.0), (39.0, 8.0)];
const KNOWN: Colour = [0.34, 0.36, 0.52, 1.0];

#[derive(Debug, Clone, Copy)]
pub(super) struct Keys<'a> {
    pub(super) known: &'a [u8],
    pub(super) lit: Option<u8>,
    pub(super) top: f32,
}

pub(super) fn colour_of(finger: u8) -> Colour {
    FINGERS.get(usize::from(finger)).copied().unwrap_or(INK)
}

pub(super) fn keyboard(canvas: &mut Canvas, keys: Keys<'_>) {
    let mut y = keys.top;
    for (letters, shift) in ROWS {
        row(canvas, keys, (letters, area(80.0 + shift, y, (14.0, 14.0))));
        y += 16.0;
    }
}

fn row(canvas: &mut Canvas, keys: Keys<'_>, line: (&[u8], Area)) {
    let mut at = line.1;
    for letter in line.0 {
        cap(canvas, keys, (*letter, at));
        at.x += 16.0;
    }
}

fn cap(canvas: &mut Canvas, keys: Keys<'_>, key: (u8, Area)) {
    let (letter, at) = key;
    let lit = keys.lit == Some(letter);
    let known = keys.known.contains(&letter);
    let resting = if known { KNOWN } else { CAP };
    canvas.rect(at, if lit { colour_of(finger_of(letter)) } else { resting });
    print(canvas, key, if lit || known { INK } else { DIM });
}

fn print(canvas: &mut Canvas, key: (u8, Area), ink: Colour) {
    let (letter, at) = key;
    canvas.text(&char::from(letter).to_string(), pen(1.0, ink).at(at.x + 5.0, at.y + 3.0));
    if matches!(letter, b'F' | b'J') {
        canvas.rect(area(at.x + 4.0, at.y + 11.0, (6.0, 1.0)), INK);
    }
}

fn placed(part: Area, to: Stamp) -> Area {
    let x = part.x.mul_add(to.size, to.x);
    let y = part.y.mul_add(to.size, to.y);
    area(x, y, (part.wide * to.size, part.tall * to.size))
}

fn mirrored(right: bool, part: Area) -> Area {
    if right { Area { x: 72.0 - part.x - part.wide, ..part } } else { part }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Glove {
    pub(super) right: bool,
    pub(super) lit: Option<u8>,
}

const fn digit_of(glove: Glove) -> Option<u8> {
    match glove.lit {
        Some(finger @ 0..4) if !glove.right => Some(finger),
        Some(finger @ 4..8) if glove.right => Some(7 - finger),
        _ => None,
    }
}

fn hand(canvas: &mut Canvas, glove: Glove, to: Stamp) {
    palm(canvas, glove.right, to);
    for (at, (x, drop)) in (0_u8..).zip(DIGITS) {
        let lit = digit_of(glove) == Some(at);
        let colour = if lit { colour_of(glove.lit.unwrap_or(0)) } else { SKIN };
        let finger = area(x, drop, (11.0, 40.0 - drop));
        canvas.rect(placed(mirrored(glove.right, finger), to), colour);
    }
}

fn palm(canvas: &mut Canvas, right: bool, to: Stamp) {
    let palm = [area(0.0, 38.0, (50.0, 34.0)), area(50.0, 46.0, (10.0, 14.0))];
    let thumb = area(58.0, 34.0, (11.0, 22.0));
    for part in palm.into_iter().chain([thumb]) {
        canvas.rect(placed(mirrored(right, part), to), SKIN);
    }
}

pub(super) fn hands(canvas: &mut Canvas, lit: &[u8], to: Stamp) {
    for right in [false, true] {
        let mine = lit.iter().copied().find(|finger| (*finger >= 4) == right);
        let shift = if right { 148.0 * to.size } else { 0.0 };
        hand(canvas, Glove { right, lit: mine }, Stamp { x: to.x + shift, ..to });
    }
}
