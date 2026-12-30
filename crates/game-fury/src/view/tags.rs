use crate::canvas::{Area, Canvas, area};
use crate::palette::{BAD, Colour, DIM, GOLD, INK, NIGHT};
use crate::text::{pen, width};

#[derive(Debug, Clone, Copy)]
pub(super) struct Tag<'a> {
    pub(super) code: &'a [u8],
    pub(super) typed: &'a [u8],
    pub(super) at: (f32, f32),
    pub(super) urgent: bool,
}

#[doc = "How much of a code has been typed, which is nothing when another code is being typed."]
fn done(tag: &Tag<'_>) -> usize {
    if tag.code.starts_with(tag.typed) { tag.typed.len() } else { 0 }
}

const fn edge(tag: &Tag<'_>, done: usize) -> Colour {
    match (done, tag.urgent) {
        (1.., _) => GOLD,
        (_, true) => BAD,
        _ => DIM,
    }
}

fn corner(code: &[u8], at: (f32, f32)) -> (f32, f32) {
    let wide = wide(code);
    ((at.0 - wide / 2.0).clamp(4.0, 316.0 - wide), at.1)
}

#[doc = "What a label covers, its border included."]
pub(crate) fn rect(code: &[u8], at: (f32, f32)) -> Area {
    let (left, top) = corner(code, at);
    area(left - 3.0, top - 2.0, (wide(code) + 6.0, 14.5))
}

#[doc = "A place on the canvas, or a step from one."]
type Spot = (f32, f32);

#[doc = "The places tried for the label of something flying, from the best: beside it, under it, over it."]
const AROUND: [(f32, f32); 14] = [
    (12.0, -6.0),
    (-12.0, -6.0),
    (0.0, 8.0),
    (0.0, -20.0),
    (0.0, -36.0),
    (0.0, 24.0),
    (44.0, -6.0),
    (-44.0, -6.0),
    (44.0, 10.0),
    (-44.0, 10.0),
    (44.0, -22.0),
    (-44.0, -22.0),
    (0.0, -52.0),
    (0.0, 40.0),
];

#[doc = "Where the label of something flying goes so that it covers none of those taken."]
pub(crate) fn placed(code: &[u8], (from, aside): (Spot, Spot), taken: &[Area]) -> Spot {
    let beside = |(dx, dy): Spot| (from.0 + dx, from.1 + dy);
    let free = |at: &Spot| !taken.iter().any(|held| held.meets(rect(code, *at)));
    let mut spots = std::iter::once(aside).chain(AROUND).map(beside);
    spots.find(free).unwrap_or_else(|| beside(aside))
}

pub(super) fn tag(canvas: &mut Canvas, tag: Tag<'_>) {
    let (wide, done) = (wide(tag.code), done(&tag));
    let (left, top) = corner(tag.code, tag.at);
    canvas.rect(rect(tag.code, tag.at), edge(&tag, done));
    canvas.rect(area(left - 2.0, top - 1.0, (wide + 4.0, 12.5)), NIGHT);
    code(canvas, (tag.code, |at| if at < done { GOLD } else { INK }), (left, top));
}

pub(super) fn wide(code: &[u8]) -> f32 {
    width(&String::from_utf8_lossy(code), 1.5)
}

#[doc = "Writes a code key by key, each in its own colour."]
pub(super) fn code(
    canvas: &mut Canvas,
    (keys, colour): (&[u8], impl Fn(usize) -> Colour),
    (mut x, y): (f32, f32),
) {
    for (at, key) in keys.iter().enumerate() {
        canvas.text(&char::from(*key).to_string(), pen(1.5, colour(at)).at(x, y));
        x += 9.0;
    }
}
