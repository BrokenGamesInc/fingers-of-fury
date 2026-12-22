#![doc = "The bitmap font the front end draws text in, seven rows to a letter."]

use crate::glyphs::{COUNT, GLYPHS, ORDER};

#[doc = "How many pixels one letter of the font holds across."]
pub(crate) const WIDE: usize = 5;

#[doc = "How many pixels one letter of the font holds up."]
pub(crate) const TALL: usize = 7;

#[doc = "The seven rows one byte draws as, blank for a byte the font holds no row for."]
#[must_use]
pub(crate) fn rows_of(byte: u8) -> [u8; TALL] {
    let at = order_of(byte);
    if COUNT <= at {
        return [0; TALL];
    }
    let mut rows = [0; TALL];
    fill_rows(&mut rows, at);
    rows
}

#[doc = "The seven rows of one letter, in the rows the line draws."]
fn fill_rows(rows: &mut [u8; TALL], at: usize) {
    let mut row = 0;
    while row < TALL {
        set_row(rows, row, at);
        row += 1;
    }
}

#[doc = "One row of one letter of the font, in the rows the line draws."]
fn set_row(rows: &mut [u8; TALL], row: usize, at: usize) {
    let held = GLYPHS.get(at).and_then(|one| one.get(row)).copied();
    if let (Some(slot), Some(byte)) = (rows.get_mut(row), held) {
        *slot = byte;
    }
}

#[doc = "The index one byte holds in the font's own order, its count for a byte it lacks."]
#[must_use]
pub(crate) fn order_of(byte: u8) -> usize {
    let mut at = COUNT;
    let mut index = 0;
    scan(byte, &mut index, &mut at);
    at
}

#[doc = "Finds one byte in the font's order, keeping the first place it sits."]
fn scan(byte: u8, index: &mut usize, at: &mut usize) {
    while *index < COUNT {
        if letter_at(*index) == byte {
            *at = *index;
        }
        *index += 1;
    }
}

#[doc = "The letter the font's own order holds at one place, zero past its last."]
#[must_use]
fn letter_at(index: usize) -> u8 {
    let held = ORDER.get(index).copied();
    held.unwrap_or(0)
}

#[doc = "True when one pixel of one letter of the font is lit."]
#[must_use]
pub(crate) fn lit_at(rows: [u8; TALL], at: usize) -> bool {
    let byte = byte_at_row(rows, at / WIDE);
    let mask = 1u8 << (WIDE - 1 - at % WIDE);
    (byte & mask) != 0
}

#[doc = "One row of the seven a letter's bitmap holds."]
#[must_use]
fn byte_at_row(rows: [u8; TALL], row: usize) -> u8 {
    let held = rows.get(row).copied();
    held.unwrap_or(0)
}
