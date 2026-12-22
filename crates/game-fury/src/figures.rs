#![doc = "The wall, the ninja and the shuriken of the block breaker, drawn as pixel art."]

use crate::bricks::brick_of;
use crate::ninja::{NINJA, STAR};
use crate::shapes::{ROWS, Spot, ball_spot, pad_spot, row_spots};
use crate::sprites::{Art, Origin, spots_of, wide_of};
use crate::view::View;

#[doc = "How many cells one pixel of the ninja is."]
const NINJA_PIXEL: f32 = 0.09;

#[doc = "How many cells one pixel of the shuriken is."]
const STAR_PIXEL: f32 = 0.3 / 7.0;

#[doc = "How far under the paddle bar the feet of the ninja stand, in cells."]
const FEET: f32 = 0.25;

#[doc = "A picture centred on the middle of one box, standing on the floor of a given height."]
#[must_use]
fn centred(art: &Art, on: &Spot, (size, high): (f32, f32)) -> Vec<Spot> {
    let wide = wide_of(art, size);
    let across = on.across + on.wide / 2.0 - wide / 2.0;
    spots_of(art, Origin { across, high, size })
}

#[doc = "The boxes of the ninja standing in one column."]
#[must_use]
pub(crate) fn ninja_of(column: i32) -> Vec<Spot> {
    let pad = pad_spot(column);
    centred(&NINJA, &pad, (NINJA_PIXEL, pad.high - FEET))
}

#[doc = "The boxes of the shuriken over one column."]
#[must_use]
pub(crate) fn star_of(column: i32) -> Vec<Spot> {
    let ball = ball_spot(column);
    centred(&STAR, &ball, (STAR_PIXEL, ball.high))
}

#[doc = "The boxes of every tile that still stands, three to a tile, said by which columns stand."]
#[must_use]
pub(crate) fn wall_of(stood: [bool; 7]) -> Vec<Spot> {
    let blocks = (0..ROWS).flat_map(|row| row_spots(row).into_iter().map(move |spot| (spot, row)));
    let standing = blocks.zip(stood.into_iter().cycle());
    standing.filter(|(_, up)| *up).flat_map(|((spot, row), _)| brick_of(spot, row)).collect()
}

#[doc = "The wall, the ninja and the shuriken of one view of the board."]
#[must_use]
pub(crate) fn breaker_of(view: &View, stood: [bool; 7]) -> Vec<Spot> {
    let ball = if view.fallen { Vec::new() } else { star_of(view.ball) };
    [wall_of(stood), ninja_of(view.paddle), ball].concat()
}
