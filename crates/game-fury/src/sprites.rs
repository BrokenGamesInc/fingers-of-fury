#![doc = "Pixel art: a picture drawn as rows of letters becomes boxes, one box to a run of one colour."]

use crate::counts::cells_of;
use crate::shapes::Spot;

#[doc = "A picture: rows of letters from the top down, and the colour each letter stands for."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Art {
    #[doc = "The rows of the picture, top first. Any letter without a colour is clear."]
    pub rows: &'static [&'static str],
    #[doc = "The colour of each letter."]
    pub palette: &'static [(u8, [f32; 4])],
}

#[doc = "Where a picture stands on the board and how big one of its pixels is, in cells."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Origin {
    #[doc = "Where the left edge of the picture sits across."]
    pub across: f32,
    #[doc = "How high above the floor the bottom edge of the picture sits."]
    pub high: f32,
    #[doc = "How many cells one pixel of the picture is."]
    pub size: f32,
}

#[doc = "Pixels of one letter that sit side by side in one row."]
struct Run {
    #[doc = "How many pixels in from the left the run starts."]
    start: usize,
    #[doc = "How many pixels the run holds."]
    len: usize,
    #[doc = "The letter of the run."]
    ink: u8,
}

#[doc = "A picture being stamped."]
struct Stamp<'a> {
    #[doc = "The picture."]
    art: &'a Art,
    #[doc = "Where it stands."]
    at: Origin,
}

#[doc = "The boxes of a picture, one for each run of one colour in each row."]
#[must_use]
pub(crate) fn spots_of(art: &Art, at: Origin) -> Vec<Spot> {
    let stamp = Stamp { art, at };
    art.rows.iter().enumerate().flat_map(|(row, text)| stamp.row(row, text)).collect()
}

impl Stamp<'_> {
    #[doc = "The boxes of one row of the picture."]
    fn row(&self, row: usize, text: &str) -> Vec<Spot> {
        runs_of(text).iter().filter_map(|run| self.spot(row, run)).collect()
    }

    #[doc = "The box one run sits in, or none for a run with no colour."]
    fn spot(&self, row: usize, run: &Run) -> Option<Spot> {
        let tint = self.art.palette.iter().find(|(ink, _)| *ink == run.ink)?.1;
        let size = self.at.size;
        let up = self.art.rows.len().saturating_sub(row + 1);
        let across = cells_of(run.start).mul_add(size, self.at.across);
        let high = cells_of(up).mul_add(size, self.at.high);
        Some(Spot { across, high, wide: cells_of(run.len) * size, tall: size, tint })
    }
}

#[doc = "The runs of one letter a row of the picture holds, left to right."]
#[must_use]
fn runs_of(text: &str) -> Vec<Run> {
    let runs = text.as_bytes().chunk_by(|first, second| first == second);
    runs.scan(0, |start, chunk| {
        let run = Run { start: *start, len: chunk.len(), ink: chunk.first().copied()? };
        *start += chunk.len();
        Some(run)
    })
    .collect()
}

#[doc = "How many cells wide a picture is when one pixel of it is one size."]
#[must_use]
pub(crate) fn wide_of(art: &Art, size: f32) -> f32 {
    let pixels = art.rows.first().map_or(0, |row| row.len());
    cells_of(pixels) * size
}
