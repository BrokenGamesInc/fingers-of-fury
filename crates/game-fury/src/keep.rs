#![doc = "The save a run holds, and the colour a page draws an item it cannot open in."]

use crate::colours;
use crate::text::{Line, line_of};

#[doc = "Whether a page holds a save to continue from."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Save {
    #[doc = "True while a save file was found on disk."]
    pub found: bool,
    #[doc = "The lesson the save reached."]
    pub lesson: game_core::LessonId,
    #[doc = "The best score the save reached."]
    pub score: u32,
}

#[doc = "True while one item of a page can be opened."]
#[must_use]
fn live_of(item: &str, save: Save) -> bool {
    item != "CONTINUE" || save.found
}

#[doc = "The colour one line of a page is drawn in, dim while the page cannot open it."]
#[must_use]
fn tint_of(line: &Line, save: Save) -> [f32; 4] {
    if live_of(line.text, save) { colours::INK } else { colours::DIM }
}

#[doc = "One line of a page, drawn in the colour its save leaves it."]
#[must_use]
pub(crate) fn dim_of(line: &Line, save: Save) -> Line {
    let place = line.place();
    line_of(line.text, place, tint_of(line, save))
}
