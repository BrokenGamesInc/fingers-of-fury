#![doc = "The blocks of the wall drawn as lacquered tiles: a body, a bright top edge and a dark foot."]

use crate::shapes::Spot;

#[doc = "How tall the bright edge and the dark foot of a tile are, in cells."]
const EDGE: f32 = 0.07;

#[doc = "The body colours of the three rows of the wall, from the bottom up: crimson, amber and jade."]
const ROW_TINTS: [[f32; 4]; 3] =
    [[0.8, 0.2, 0.24, 1.0], [0.95, 0.62, 0.2, 1.0], [0.22, 0.7, 0.52, 1.0]];

#[doc = "The colour of one row of the wall."]
#[must_use]
fn tint_of(row: usize) -> [f32; 4] {
    ROW_TINTS.get(row).copied().unwrap_or(ROW_TINTS[0])
}

#[doc = "A colour mixed toward white by a share."]
#[must_use]
fn lighter(tint: [f32; 4], share: f32) -> [f32; 4] {
    let [red, green, blue, alpha] = tint;
    let mix = |part: f32| part.mul_add(1.0 - share, share);
    [mix(red), mix(green), mix(blue), alpha]
}

#[doc = "A colour scaled toward black by a share kept."]
#[must_use]
fn darker(tint: [f32; 4], kept: f32) -> [f32; 4] {
    let [red, green, blue, alpha] = tint;
    [red * kept, green * kept, blue * kept, alpha]
}

#[doc = "The bright top edge of one block of the wall."]
#[must_use]
fn crown_of(block: Spot, body: [f32; 4]) -> Spot {
    Spot { high: block.high + block.tall - EDGE, tall: EDGE, tint: lighter(body, 0.4), ..block }
}

#[doc = "The three boxes one block of one row of the wall is drawn with: body, top edge and foot."]
#[must_use]
pub(crate) fn brick_of(block: Spot, row: usize) -> [Spot; 3] {
    let body = tint_of(row);
    let foot = Spot { tall: EDGE, tint: darker(body, 0.6), ..block };
    [Spot { tint: body, ..block }, crown_of(block, body), foot]
}
