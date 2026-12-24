use crate::canvas::{Canvas, WIDE, area, whole};
use crate::font::{GLYPHS, ORDER};
use crate::palette::Colour;

const STEP: f32 = 6.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pen {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) size: f32,
    pub(crate) colour: Colour,
}

pub(crate) const fn pen(size: f32, colour: Colour) -> Pen {
    Pen { x: 0.0, y: 0.0, size, colour }
}

impl Pen {
    pub(crate) const fn at(self, x: f32, y: f32) -> Self {
        Self { x, y, ..self }
    }
}

#[doc = "Keys as letters with a space between them."]
pub(crate) fn spelled(keys: &[u8]) -> String {
    let names: Vec<String> = keys.iter().map(|key| char::from(*key).to_string()).collect();
    names.join(" ")
}

pub(crate) fn width(text: &str, size: f32) -> f32 {
    let letters = whole(u32::try_from(text.len()).unwrap_or(0));
    letters.mul_add(STEP, -1.0).max(0.0) * size
}

impl Canvas {
    pub(crate) fn text(&mut self, text: &str, mut pen: Pen) {
        for byte in text.bytes() {
            self.letter(byte, pen);
            pen.x = STEP.mul_add(pen.size, pen.x);
        }
    }

    pub(crate) fn centred(&mut self, text: &str, pen: Pen) {
        let x = (WIDE - width(text, pen.size)) / 2.0;
        self.text(text, pen.at(x, pen.y));
    }

    fn letter(&mut self, byte: u8, mut pen: Pen) {
        let Some(glyph) = ORDER.iter().position(|held| *held == byte) else { return };
        for bits in GLYPHS.get(glyph).into_iter().flatten() {
            self.row(*bits, pen);
            pen.y += pen.size;
        }
    }

    fn row(&mut self, bits: u8, pen: Pen) {
        for column in (0_u8..5).filter(|column| bits & (16 >> column) != 0) {
            let x = f32::from(column).mul_add(pen.size, pen.x);
            self.rect(area(x, pen.y, (pen.size, pen.size)), pen.colour);
        }
    }
}
