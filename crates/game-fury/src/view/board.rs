use crate::art::Stamp;
use crate::canvas::{Area, Canvas, area};
use crate::palette::{CAP, Colour, DIM, FINGERS, GOLD, GOOD, HARD, INK, SHAKY, SKIN};
use crate::text::pen;
use game_core::{Habits, Health, ROWS, THUMB, finger_of, text};

const SHIFTS: [f32; 3] = [0.0, 4.0, 12.0];
const DIGITS: [(f32, f32); 4] = [(0.0, 14.0), (13.0, 5.0), (26.0, 0.0), (39.0, 8.0)];
const KNOWN: Colour = [0.34, 0.36, 0.52, 1.0];

#[derive(Debug, Clone, Copy)]
pub(super) struct Keys<'a> {
    pub(super) known: &'a [u8],
    pub(super) lit: Option<u8>,
    pub(super) top: f32,
    pub(super) blank: bool,
}

pub(super) fn colour_of(finger: u8) -> Colour {
    FINGERS.get(usize::from(finger)).copied().unwrap_or(GOLD)
}

#[doc = "A key and the finger that types it, in words."]
pub(super) fn named(key: u8) -> String {
    let name = if key == b' ' { text("bar").to_owned() } else { char::from(key).to_string() };
    format!("{name}: {}", text(&format!("finger{}", finger_of(key))))
}

fn space_bar(canvas: &mut Canvas, keys: Keys<'_>) {
    let lit = keys.lit == Some(b' ');
    canvas.rect(area(128.0, keys.top + 48.0, (80.0, 6.0)), if lit { GOLD } else { CAP });
}

pub(super) fn keyboard(canvas: &mut Canvas, keys: Keys<'_>) {
    space_bar(canvas, keys);
    painted(canvas, keys.top, |letter| {
        let lit = keys.lit == Some(letter);
        if lit { (colour_of(finger_of(letter)), INK) } else { unlit(keys, letter) }
    });
}

fn unlit(keys: Keys<'_>, letter: u8) -> (Colour, Colour) {
    let faint = if keys.blank { CAP } else { DIM };
    if keys.known.contains(&letter) { (KNOWN, INK) } else { (CAP, faint) }
}

#[doc = "The keyboard with a colour for how well each key is known."]
pub(super) fn health(canvas: &mut Canvas, habits: &Habits, top: f32) {
    painted(canvas, top, |letter| shade_of(habits.health(letter)));
}

pub(super) const fn shade_of(health: Health) -> (Colour, Colour) {
    match health {
        Health::Unmet => (CAP, DIM),
        Health::Good => (GOOD, INK),
        Health::Shaky => (SHAKY, INK),
        Health::Hard => (HARD, INK),
    }
}

fn painted(canvas: &mut Canvas, top: f32, paint: impl Fn(u8) -> (Colour, Colour)) {
    for ((letters, shift), row) in ROWS.into_iter().zip(SHIFTS).zip([0.0, 16.0, 32.0]) {
        let mut at = area(80.0 + shift, top + row, (14.0, 14.0));
        for letter in letters {
            cap(canvas, (*letter, at), paint(*letter));
            at.x += 16.0;
        }
    }
}

fn cap(canvas: &mut Canvas, key: (u8, Area), (back, ink): (Colour, Colour)) {
    canvas.rect(key.1, back);
    print(canvas, key, ink);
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
    pub(super) thumb: bool,
}

const fn digit_of(glove: Glove) -> Option<u8> {
    match glove.lit {
        Some(finger @ 0..4) if !glove.right => Some(finger),
        Some(finger @ 4..8) if glove.right => Some(7 - finger),
        _ => None,
    }
}

fn hand(canvas: &mut Canvas, glove: Glove, to: Stamp) {
    palm(canvas, glove, to);
    for (at, (x, drop)) in (0_u8..).zip(DIGITS) {
        let lit = digit_of(glove) == Some(at);
        let colour = if lit { colour_of(glove.lit.unwrap_or(0)) } else { SKIN };
        let finger = area(x, drop, (11.0, 40.0 - drop));
        canvas.rect(placed(mirrored(glove.right, finger), to), colour);
    }
}

fn palm(canvas: &mut Canvas, glove: Glove, to: Stamp) {
    let palm = [area(0.0, 38.0, (50.0, 34.0)), area(50.0, 46.0, (10.0, 14.0))];
    let thumb = area(58.0, 34.0, (11.0, 22.0));
    for part in palm {
        canvas.rect(placed(mirrored(glove.right, part), to), SKIN);
    }
    let colour = if glove.thumb { GOLD } else { SKIN };
    canvas.rect(placed(mirrored(glove.right, thumb), to), colour);
}

pub(super) fn hands(canvas: &mut Canvas, lit: &[u8], to: Stamp) {
    let thumb = lit.contains(&THUMB);
    for right in [false, true] {
        let mine = lit.iter().copied().find(|finger| (*finger >= 4) == right);
        let shift = if right { 148.0 * to.size } else { 0.0 };
        hand(canvas, Glove { right, lit: mine, thumb }, Stamp { x: to.x + shift, ..to });
    }
}
