#![doc = "One frame of each page of the front end, and the boxes a mouse can touch on it."]

use crate::draw::{Draw, page as draw_page};
use crate::hud::{Show, credit_lines, lesson_lines, menu_lines, option_lines};
use crate::options::Held;
use crate::shapes::Spot;
use crate::spot::boxes_of;
use crate::text::{Line, pixels_of};

#[doc = "What one page of the front end holds: its lines of text and the boxes a mouse can touch."]
#[derive(Default)]
pub(crate) struct Page {
    #[doc = "The lines of text the page draws."]
    pub lines: Vec<Line>,
    #[doc = "The boxes a mouse can touch on the page, in the order the page reads them."]
    pub boxes: Vec<Spot>,
}

#[doc = "One page of the front end, held over its lines and its touch boxes."]
#[must_use]
pub(crate) fn page_of(lines: Vec<Line>) -> Page {
    let boxes = boxes_of(&lines);
    Page { lines, boxes }
}

#[doc = "The one frame the menu page draws."]
#[must_use]
pub(crate) fn menu_of(show: Show) -> Page {
    page_of(menu_lines(show))
}

#[doc = "The one frame the levels page draws."]
#[must_use]
pub(crate) fn levels_of(show: Show) -> Page {
    page_of(lesson_lines(show))
}

#[doc = "The one frame the options page draws."]
#[must_use]
pub(crate) fn options_of(held: &Held) -> Page {
    page_of(option_lines(held))
}

#[doc = "The one frame the credits page draws."]
#[must_use]
pub(crate) fn credits_of() -> Page {
    page_of(credit_lines())
}

#[doc = "Draws one page of the front end's text on the board."]
pub(crate) unsafe fn page_on(board: &mut Draw, held: &Page) {
    let boxes = pixels_of_lines(&held.lines);
    unsafe { draw_page(board, &boxes) };
}

#[doc = "The boxes every line of the page's text sits in."]
#[must_use]
pub(crate) fn pixels_of_lines(lines: &[Line]) -> Vec<Spot> {
    let mut held = Vec::new();
    for line in lines {
        held.extend(pixels_of(line));
    }
    held
}
