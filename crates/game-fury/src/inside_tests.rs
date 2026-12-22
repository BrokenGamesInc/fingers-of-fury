#![doc = "The board edge checks the page tests share."]

use crate::shapes::cells_of;
use crate::text::wide_at;

#[doc = "Checks a line of text stays inside the left, right and floor edges of the board."]
pub(crate) fn assert_inside(text: &str, across: f32, high: f32, size: f32) {
    let wide = wide_at(text, size);
    assert!(across >= 0.0, "{text} starts inside the left edge");
    assert!(across + wide <= cells_of(), "{text} ends inside the right edge");
    assert!(high >= 0.0, "{text} sits above the floor");
}
