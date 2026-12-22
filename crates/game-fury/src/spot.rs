#![doc = "Where a letter of the menu, the levels page or the options page sits on the board."]

use crate::shapes::Spot;
use crate::text::Line;

#[doc = "How wide a touch box stands off the letters it covers, in cells."]
pub(crate) const MARK: f32 = 0.35;

#[doc = "How tall a touch box is, in board cells."]
pub(crate) const TALL: f32 = 1.2;

#[doc = "The box one line of a page sits in, sized to the letters it holds."]
#[must_use]
pub(crate) fn spot_of(line: &Line) -> Spot {
    let wide = crate::text::wide_of(line.text) + MARK + MARK;
    let place = line.place();
    let spot = crate::page::spot_of(place, wide, TALL);
    let across = spot.across - MARK;
    Spot { across, ..spot }
}

#[doc = "The boxes a player can touch on one page, in the order the page reads them."]
#[must_use]
pub(crate) fn boxes_of(lines: &[Line]) -> Vec<Spot> {
    lines.iter().map(spot_of).collect()
}

#[doc = "The place of a list of items one point of the board stands on, or None off every item."]
#[must_use]
pub(crate) fn item_at(boxes: &[Spot], x: f32, y: f32) -> Option<usize> {
    for (at, spot) in boxes.iter().enumerate() {
        if in_box_of(spot, x, y) {
            return Some(at);
        }
    }
    None
}

#[doc = "True while one point of the board sits inside one box of the board."]
#[must_use]
const fn in_box_of(spot: &Spot, x: f32, y: f32) -> bool {
    let inside = spot.across <= x && x <= spot.across + spot.wide;
    let over = spot.high <= y && y <= spot.high + spot.tall;
    inside && over
}
