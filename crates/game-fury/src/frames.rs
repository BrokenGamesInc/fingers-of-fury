#![doc = "What one page of the front end holds: boxes, lines of text and the boxes a mouse can touch."]

use crate::shapes::Spot;
use crate::text::{Line, pixels_of};
use game_core::Key;

#[doc = "The low-res frame one page draws into, in pixels. A mini game picks its own."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Res {
    #[doc = "How many pixels the frame is wide."]
    pub wide: i32,
    #[doc = "How many pixels the frame is tall."]
    pub tall: i32,
}

impl Default for Res {
    #[doc = "The frame a page draws into when it names none: the NES screen."]
    fn default() -> Self {
        Self { wide: 256, tall: 240 }
    }
}

#[doc = "What one page of the front end holds."]
#[derive(Debug, Default)]
pub(crate) struct Page {
    #[doc = "The low-res frame the page draws into."]
    pub res: Res,
    #[doc = "The boxes drawn first, under the text."]
    pub shapes: Vec<Spot>,
    #[doc = "The lines of text the page draws."]
    pub lines: Vec<Line>,
    #[doc = "The boxes a mouse can touch on the page, each with the key a touch stands for."]
    pub touches: Vec<(Spot, Key)>,
}

impl Page {
    #[doc = "The key a touch of one point of the board stands for, or none off every touch box."]
    #[must_use]
    pub(crate) fn touched(&self, x: f32, y: f32) -> Option<Key> {
        self.touches.iter().find(|(spot, _)| inside(spot, x, y)).map(|(_, key)| *key)
    }

    #[doc = "Every box the page puts down: its shapes, then the lit pixels of its text."]
    #[must_use]
    pub(crate) fn boxes(&self) -> Vec<Spot> {
        let text = self.lines.iter().flat_map(pixels_of);
        self.shapes.iter().copied().chain(text).collect()
    }
}

#[doc = "True while one point of the board sits inside one box of the board."]
#[must_use]
const fn inside(spot: &Spot, x: f32, y: f32) -> bool {
    let across = spot.across <= x && x <= spot.across + spot.wide;
    let over = spot.high <= y && y <= spot.high + spot.tall;
    across && over
}
