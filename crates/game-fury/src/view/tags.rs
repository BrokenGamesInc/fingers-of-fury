use crate::canvas::{Canvas, area};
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

pub(super) fn tag(canvas: &mut Canvas, tag: Tag<'_>) {
    let (wide, done) = (wide(tag.code), done(&tag));
    let (left, top) = ((tag.at.0 - wide / 2.0).clamp(4.0, 316.0 - wide), tag.at.1);
    canvas.rect(area(left - 3.0, top - 2.0, (wide + 6.0, 14.5)), edge(&tag, done));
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
