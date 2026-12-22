#![doc = "What flashes when a key is tapped: a frame round the board and sparks over a broken column."]

use crate::colours::{ACCENT, BAD};
use crate::drill::{cleared_of, warming};
use crate::scenery::SPARK;
use crate::shapes::{Spot, cells_of};
use crate::sprites::{Origin, spots_of};
use crate::tap::Tap;
use game_core::Lesson;

#[doc = "How thick the frame round the board is, in cells."]
const THICK: f32 = 0.07;

#[doc = "How many cells one pixel of a spark is."]
const SPARK_PIXEL: f32 = 0.07;

#[doc = "Where the three sparks of a broken column sit, in cells across and high from the column's corner."]
const SPARKS: [(f32, f32); 3] = [(0.12, 4.75), (0.55, 5.35), (0.3, 5.7)];

#[doc = "One box of the frame."]
const fn edge(spot: (f32, f32, f32, f32), tint: [f32; 4]) -> Spot {
    Spot { across: spot.0, high: spot.1, wide: spot.2, tall: spot.3, tint }
}

#[doc = "The colour a tap flashes the frame in, or none for a quiet tap."]
#[must_use]
const fn tint_of(tap: Tap) -> Option<[f32; 4]> {
    match tap {
        Tap::Quiet => None,
        Tap::Hit => Some(ACCENT),
        Tap::Miss => Some(BAD),
    }
}

#[doc = "The frame round the board a tap flashes: red for a miss, gold for a hit, none for a quiet tap."]
#[must_use]
pub(crate) fn frame_of(tap: Tap) -> Vec<Spot> {
    let Some(tint) = tint_of(tap) else { return Vec::new() };
    let side = cells_of();
    vec![
        edge((0.0, 0.0, side, THICK), tint),
        edge((0.0, side - THICK, side, THICK), tint),
        edge((0.0, 0.0, THICK, side), tint),
        edge((side - THICK, 0.0, THICK, side), tint),
    ]
}

#[doc = "The sparks over the column the last right tap broke."]
#[must_use]
pub(crate) fn sparks_of(lesson: &Lesson, tap: Tap) -> Vec<Spot> {
    if tap != Tap::Hit || !warming(lesson) {
        return Vec::new();
    }
    let broke = cleared_of(lesson);
    if broke == 0 {
        return Vec::new();
    }
    spark_over(broke - 1)
}

#[doc = "The three sparks of one broken column, counted from the left of the board."]
#[must_use]
fn spark_over(broke: usize) -> Vec<Spot> {
    let left = crate::counts::cells_of(broke);
    SPARKS
        .iter()
        .flat_map(|(across, high)| {
            spots_of(&SPARK, Origin { across: left + across, high: *high, size: SPARK_PIXEL })
        })
        .collect()
}
