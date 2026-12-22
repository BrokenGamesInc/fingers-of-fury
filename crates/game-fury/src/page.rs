#![doc = "Where each line of one page of the front end sits, placed by its own width."]

use crate::hold::held_of;
use crate::text::{Line, Place, line_of, place_of, tall_of, wide_of};

#[doc = "How many cells the board holds up, which the pages measure from."]
pub(crate) const SPAN: f32 = 7.0;

#[doc = "How far the two lines of a page stand apart, in cells."]
pub(crate) const LEAD: f32 = 0.35;

#[doc = "How far one line of a page sits above the one under it, in cells."]
#[must_use]
pub(crate) const fn line_step() -> f32 {
    tall_of() + LEAD
}

#[doc = "One count of rows, as the float the placement scales by."]
const fn cells_of(row: usize) -> f32 {
    crate::counts::cells_of(row)
}

#[doc = "How high one row of a page sits above the floor, in cells."]
#[must_use]
pub(crate) const fn high_of(row: usize) -> f32 {
    line_step().mul_add(-cells_of(row + 1), SPAN)
}

#[doc = "Where one line of a page sits, placed by its own width and its row."]
#[must_use]
pub(crate) fn at_row(text: &str, row: usize) -> Place {
    let across = (SPAN - wide_of(text)) / 2.0;
    place_of(across, high_of(row))
}

#[doc = "One line of the page's text, in the colour the letters are drawn in."]
#[must_use]
pub(crate) fn ink_of(text: &'static str, row: usize) -> Line {
    line_of(text, at_row(text, row), crate::colours::INK)
}

#[doc = "One line of the page's text, held the way a frame draws it."]
#[must_use]
pub(crate) fn held_at(text: &str, row: usize) -> Line {
    let kept = held_of(text);
    line_of(kept, at_row(kept, row), crate::colours::INK)
}

#[doc = "The box one line of a page sits in, at one size."]
#[must_use]
pub(crate) const fn spot_of(place: Place, wide: f32, tall: f32) -> crate::shapes::Spot {
    let across = place.across;
    let high = place.high;
    crate::shapes::Spot { across, high, wide, tall, tint: crate::colours::INK }
}
