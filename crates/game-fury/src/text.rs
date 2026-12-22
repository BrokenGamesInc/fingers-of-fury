#![doc = "The text one frame draws: lines of letters and digits, built from the bitmap font."]

use crate::font::{TALL, WIDE, lit_at, rows_of};
use crate::shapes::Spot;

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
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Line {
    #[doc = "The letters of the line, in the order they are read."]
    pub text: &'static str,
    #[doc = "Where the line sits across, in cells."]
    pub across: f32,
    #[doc = "How high above the floor the line sits, in cells."]
    pub high: f32,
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

#[doc = "A line of one text, in one place, in one colour."]
#[must_use]
pub(crate) const fn line_of(text: &'static str, place: Place, tint: [f32; 4]) -> Line {
    Line { text, across: place.across, high: place.high, tint }
}

#[doc = "A place on the board, in cells."]
#[must_use]
pub(crate) const fn place_of(across: f32, high: f32) -> Place {
    Place { across, high }
}

#[doc = "How wide one text is, in cells, the gap after its last letter left out."]
#[must_use]
pub(crate) fn wide_of(text: &str) -> f32 {
    let step = cells_of(WIDE + GAP) * PIXEL;
    cells_of(text.len()).mul_add(step, 0.0)
}

impl Line {
    #[doc = "Where the line sits on the board, in cells."]
    #[must_use]
    pub(crate) const fn place(&self) -> Place {
        Place { across: self.across, high: self.high }
    }

    #[doc = "The box one pixel of the line's letters sits in, counted row by row from the top."]
    #[must_use]
    pub(crate) const fn at(&self, letter: usize, pixel: usize) -> Spot {
        let row = pixel / WIDE;
        let step = cells_of(letter * (WIDE + GAP)).mul_add(PIXEL, self.across);
        let across = cells_of(pixel % WIDE).mul_add(PIXEL, step);
        let up = cells_of(TALL - 1 - row).mul_add(PIXEL, self.high);
        Spot { across, high: up, wide: PIXEL, tall: PIXEL, tint: self.tint }
    }
}

#[doc = "The box every lit pixel of the line sits in."]
#[must_use]
pub(crate) fn pixels_of(line: &Line) -> Vec<Spot> {
    lit_all(line)
}

#[doc = "The boxes the lit pixels of every letter of the line sit in, one letter at a time."]
#[must_use]
fn lit_all(line: &Line) -> Vec<Spot> {
    let mut held = Vec::new();
    let mut letter = 0;
    while letter < line.text.len() {
        held.extend(lit_line(line, letter));
        letter += 1;
    }
    held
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
