use crate::canvas::{Canvas, area};
use crate::palette::{Colour, INK, SKIN};

const SUIT: Colour = [0.16, 0.19, 0.36, 1.0];
const SHEEN: Colour = [0.28, 0.34, 0.55, 1.0];
const SCARF: Colour = [0.9, 0.2, 0.22, 1.0];
const STEEL: Colour = [0.78, 0.82, 0.9, 1.0];
const HEART: Colour = [0.3, 0.32, 0.4, 1.0];

pub(crate) const NINJA: [&str; 12] = [
    "....kkkk....",
    "...khkkkk...",
    "..rrrrrrrr.r",
    "..ksswwssk.r",
    "...kkkkkk...",
    "..khkkkkhk..",
    ".kkkkrrkkkk.",
    ".kkkkrrkkkk.",
    ".kkkkkkkkkk.",
    "..kkk..kkk..",
    "..kkk..kkk..",
    ".kkkk..kkkk.",
];

pub(crate) const STAR: [&str; 7] =
    ["...t...", "...t...", "..tdt..", "tttdttt", "..tdt..", "...t...", "...t..."];

fn colour_of(mark: u8) -> Option<Colour> {
    let held = [(b'k', SUIT), (b'h', SHEEN), (b'r', SCARF), (b's', SKIN), (b'w', INK)];
    let steel = [(b't', STEEL), (b'd', HEART)];
    held.iter().chain(&steel).find(|(key, _)| *key == mark).map(|(_, colour)| *colour)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Stamp {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) size: f32,
}

pub(crate) const fn stamp(x: f32, y: f32, size: f32) -> Stamp {
    Stamp { x, y, size }
}

impl Canvas {
    pub(crate) fn art(&mut self, rows: &[&str], mut to: Stamp) {
        for row in rows {
            self.art_row(row, to);
            to.y += to.size;
        }
    }

    fn art_row(&mut self, row: &str, mut to: Stamp) {
        for mark in row.bytes() {
            self.dot(mark, to);
            to.x += to.size;
        }
    }

    fn dot(&mut self, mark: u8, to: Stamp) {
        if let Some(colour) = colour_of(mark) {
            self.rect(area(to.x, to.y, (to.size, to.size)), colour);
        }
    }
}
