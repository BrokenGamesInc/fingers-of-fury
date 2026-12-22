#![doc = "The text one frame draws: lines of letters and digits, built from the bitmap font."]

use crate::font::{TALL, WIDE, lit_at, rows_of};
use crate::shapes::Spot;
use std::borrow::Cow;

#[doc = "How many pixels stand between two letters, in pixels."]
pub(crate) const GAP: usize = 2;

#[doc = "How many board cells one pixel of the font is."]
pub(crate) const PIXEL: f32 = 0.05;

#[doc = "How tall one line of the font is, in board cells."]
#[must_use]
pub(crate) const fn tall_of() -> f32 {
    cells_of(TALL) * PIXEL
}

#[doc = "One line of text, drawn in board cells."]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Line {
    #[doc = "The letters of the line, in the order they are read."]
    pub text: Cow<'static, str>,
    #[doc = "Where the line sits across, in cells."]
    pub across: f32,
    #[doc = "How high above the floor the line sits, in cells."]
    pub high: f32,
    #[doc = "How many cells one pixel of the font is on this line."]
    pub size: f32,
    #[doc = "The colour the letters are drawn in."]
    pub tint: [f32; 4],
}

#[doc = "Where a line of text sits on the board, in cells."]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    #[doc = "Where the line sits across, in cells."]
    pub across: f32,
    #[doc = "How high above the floor the line sits, in cells."]
    pub high: f32,
}

#[doc = "A line of one text, in one place, in one colour, at the size of the font."]
#[must_use]
pub(crate) fn line_of(text: impl Into<Cow<'static, str>>, place: Place, tint: [f32; 4]) -> Line {
    Line { text: text.into(), across: place.across, high: place.high, size: PIXEL, tint }
}

#[doc = "A place on the board, in cells."]
#[must_use]
pub(crate) const fn place_of(across: f32, high: f32) -> Place {
    Place { across, high }
}

#[doc = "How wide one text is at one pixel size, in cells, the gap after its last letter left out."]
#[must_use]
pub(crate) fn wide_at(text: &str, size: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let step = cells_of(WIDE + GAP) * size;
    cells_of(text.len()).mul_add(step, -(cells_of(GAP) * size))
}

#[doc = "How wide one text is at the size of the font, in cells."]
#[must_use]
pub(crate) fn wide_of(text: &str) -> f32 {
    wide_at(text, PIXEL)
}

impl Line {
    #[doc = "The same line with each pixel of the font drawn at another size."]
    #[must_use]
    pub(crate) fn sized(self, size: f32) -> Self {
        Self { size, ..self }
    }

    #[doc = "The box one pixel of the line's letters sits in, counted row by row from the top."]
    #[must_use]
    pub(crate) const fn at(&self, letter: usize, pixel: usize) -> Spot {
        let row = min_of(pixel / WIDE, TALL - 1);
        let step = cells_of(letter * (WIDE + GAP)).mul_add(self.size, self.across);
        let across = cells_of(pixel % WIDE).mul_add(self.size, step);
        let up = cells_of(TALL - 1 - row).mul_add(self.size, self.high);
        Spot { across, high: up, wide: self.size, tall: self.size, tint: self.tint }
    }
}

#[doc = "The smaller of two counts."]
#[must_use]
const fn min_of(first: usize, second: usize) -> usize {
    if first < second { first } else { second }
}

#[doc = "The box every lit pixel of the line sits in."]
#[must_use]
pub(crate) fn pixels_of(line: &Line) -> Vec<Spot> {
    (0..line.text.len()).flat_map(|letter| lit_line(line, letter)).collect()
}

#[doc = "The boxes the lit pixels of one letter of the line sit in."]
#[must_use]
fn lit_line(line: &Line, letter: usize) -> Vec<Spot> {
    lit_row(line, letter, rows_of(byte_at(line, letter)))
}

#[doc = "The boxes the lit pixels of one letter of the line sit in, from its bitmap rows."]
#[must_use]
fn lit_row(line: &Line, letter: usize, rows: [u8; TALL]) -> Vec<Spot> {
    (0..WIDE * TALL)
        .filter(|pixel| lit_at(rows, *pixel))
        .map(|pixel| line.at(letter, pixel))
        .collect()
}

#[doc = "The byte one letter of the line holds, or a space past its last."]
#[must_use]
fn byte_at(line: &Line, letter: usize) -> u8 {
    line.text.as_bytes().get(letter).copied().unwrap_or(b' ')
}

#[doc = "One count of font pixels as board cells."]
#[must_use]
const fn cells_of(count: usize) -> f32 {
    crate::counts::cells_of(count)
}
