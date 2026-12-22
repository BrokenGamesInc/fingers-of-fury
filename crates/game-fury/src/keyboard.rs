#![doc = "The on screen keyboard of the play page: a cap for each letter, the asked one lit in its finger's colour."]

use crate::colours::{CAP, CAP_LEARNED, INK, SKY};
use crate::fingers::tint_of;
use crate::shapes::Spot;
use crate::text::{Line, line_of, place_of, tall_of, wide_of};
use game_core::{Lesson, finger_of, key_of_byte};

#[doc = "The letters of the three rows of the keyboard, top row first."]
const ROWS: [&str; 3] = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

#[doc = "How far each row sits right of the left edge of the keyboard, in cells."]
const SHIFT: [f32; 3] = [0.0, 0.2, 0.5];

#[doc = "How far the left edge of the keyboard sits from the left of the board, in cells."]
const LEFT: f32 = 0.3;

#[doc = "How far one cap stands from the next across, in cells."]
const PITCH: f32 = 0.62;

#[doc = "How big one cap is, in cells."]
const SIDE: f32 = 0.52;

#[doc = "How high the bottom row of the keyboard sits above the floor, in cells."]
const BASE: f32 = 0.5;

#[doc = "How far one row of the keyboard stands above the one under it, in cells."]
const RISE: f32 = 0.55;

#[doc = "The caps of the keyboard: the boxes, then the letters on them."]
#[must_use]
pub(crate) fn caps_of(lesson: &Lesson) -> (Vec<Spot>, Vec<Line>) {
    (0..ROWS.len()).flat_map(|row| row_caps(lesson, row)).unzip()
}

#[doc = "The caps of one row of the keyboard, counted from the top."]
#[must_use]
fn row_caps(lesson: &Lesson, row: usize) -> Vec<(Spot, Line)> {
    let letters = ROWS.get(row).copied().unwrap_or("");
    letters.bytes().enumerate().map(|(at, byte)| cap_of(lesson, byte, (row, at))).collect()
}

#[doc = "One cap: its box and its letter, by the row and place it sits in."]
#[must_use]
fn cap_of(lesson: &Lesson, byte: u8, at: (usize, usize)) -> (Spot, Line) {
    let (tint, asked) = tint_for(lesson, byte);
    let spot = spot_at(at, tint);
    (spot, letter_on(&spot, byte, if asked { SKY } else { INK }))
}

#[doc = "The box of the cap in one row and place of the keyboard."]
#[must_use]
fn spot_at(at: (usize, usize), tint: [f32; 4]) -> Spot {
    let shift = SHIFT.get(at.0).copied().unwrap_or(0.0);
    let across = crate::counts::cells_of(at.1).mul_add(PITCH, LEFT + shift);
    let high = crate::counts::cells_of(ROWS.len() - 1 - at.0).mul_add(RISE, BASE);
    Spot { across, high, wide: SIDE, tall: SIDE, tint }
}

#[doc = "The letter a cap carries, centred on the cap."]
#[must_use]
fn letter_on(cap: &Spot, byte: u8, tint: [f32; 4]) -> Line {
    let text = char::from(byte).to_string();
    let across = cap.across + (SIDE - wide_of(&text)) / 2.0;
    let high = cap.high + (SIDE - tall_of()) / 2.0;
    line_of(text, place_of(across, high), tint)
}

#[doc = "The colour of the cap one letter stands on, and whether the letter is the one asked."]
#[must_use]
fn tint_for(lesson: &Lesson, byte: u8) -> ([f32; 4], bool) {
    let Some(key) = key_of_byte(byte) else { return (CAP, false) };
    if key == lesson.asks() {
        (tint_of(finger_of(key)), true)
    } else if lesson.learned().contains(&key) {
        (CAP_LEARNED, false)
    } else {
        (CAP, false)
    }
}
