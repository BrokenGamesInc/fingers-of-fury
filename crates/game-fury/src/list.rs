#![doc = "A page that lists keyed rows: each row is a key hint, a text and a box a mouse can touch."]

use crate::colours::{ACCENT, DIM, INK};
use crate::frames::Page;
use crate::page::{LEAD, high_of, tinted_of};
use crate::shapes::Spot;
use crate::text::{line_of, place_of, tall_of, wide_of};
use game_core::{Key, letter_of};

#[doc = "How far a touch box stands off the letters it covers, in cells."]
const MARK: f32 = 0.35;

#[doc = "How far the text of a row sits right of its key hint, in cells."]
const HINT: f32 = 0.7;

#[doc = "One row of a list: the key it answers to, its text, the line it sits on and whether it opens."]
#[derive(Debug, Clone)]
pub(crate) struct Row {
    #[doc = "The key the row answers to."]
    pub key: Key,
    #[doc = "The text of the row, after its key hint."]
    pub text: String,
    #[doc = "The line of the page the row sits on."]
    pub line: usize,
    #[doc = "False while the page cannot open the row."]
    pub live: bool,
}

#[doc = "A row that opens."]
#[must_use]
pub(crate) fn row_of(key: Key, text: impl Into<String>, line: usize) -> Row {
    Row { key, text: text.into(), line, live: true }
}

impl Row {
    #[doc = "The same row, open or shut."]
    #[must_use]
    pub(crate) fn when(self, live: bool) -> Self {
        Self { live, ..self }
    }
}

#[doc = "A page of one title and rows, the rows left aligned as one block in the middle."]
#[must_use]
pub(crate) fn list_page(title: &'static str, rows: &[Row]) -> Page {
    let across = across_of(rows);
    let mut page = Page::default();
    page.lines.push(tinted_of(title, 0, ACCENT));
    for row in rows {
        add_row(&mut page, row, across);
    }
    page
}

#[doc = "Where the left edge of the block of rows sits, in cells."]
#[must_use]
fn across_of(rows: &[Row]) -> f32 {
    let wide = rows.iter().map(|row| wide_of(&row.text)).fold(0.0, f32::max);
    (crate::page::SPAN - wide - HINT) / 2.0
}

#[doc = "Puts one row on the page: its key hint, its text and its touch box."]
fn add_row(page: &mut Page, row: &Row, across: f32) {
    let place = place_of(across, high_of(row.line));
    let tint = if row.live { INK } else { DIM };
    let hint = if row.live { ACCENT } else { DIM };
    page.lines.push(line_of(letter_of(row.key).to_ascii_uppercase().to_string(), place, hint));
    let text = place_of(across + HINT, place.high);
    page.lines.push(line_of(row.text.clone(), text, tint));
    page.touches.push((touch_of(row, across), row.key));
}

#[doc = "The box a mouse touches to press one row."]
#[must_use]
fn touch_of(row: &Row, across: f32) -> Spot {
    let wide = HINT + wide_of(&row.text) + MARK + MARK;
    let high = high_of(row.line) - LEAD / 2.0;
    Spot { across: across - MARK, high, wide, tall: tall_of() + LEAD, tint: INK }
}
