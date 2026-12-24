use super::Feel;
use super::board::{colour_of, hands};
use crate::art::stamp;
use crate::canvas::{Canvas, TALL, area, part};
use crate::icons::HEART;
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, INK};
use crate::text::pen;
use game_core::{FOCUS, FURY, Fight, Foe, Record, finger_of, text};

#[derive(Debug, Clone, Copy)]
struct Bar {
    y: f32,
    fill: f32,
    colour: Colour,
}

#[derive(Debug, Clone)]
pub(super) struct Status<'a> {
    pub(super) record: &'a Record,
    pub(super) title: String,
    pub(super) mortal: bool,
}

pub(super) fn hud(canvas: &mut Canvas, status: &Status<'_>, feel: Feel) {
    let record = status.record;
    let score = format!("{} {}", text("score"), record.score);
    canvas.text(&score, pen(1.5, INK).at(6.0, 6.0));
    let best = format!("{} {}", text("hi"), feel.best.max(record.score));
    canvas.text(&best, pen(1.0, DIM).at(6.0, 20.0));
    combo(canvas, record);
    footer(canvas, &status.title);
    gauges(canvas, status, feel);
}

fn combo(canvas: &mut Canvas, record: &Record) {
    let combo = format!("{} {}  X{}", text("combo"), record.tally.combo, record.multiplier());
    if record.tally.combo > 1 {
        canvas.centred(&combo, pen(1.0, GOLD).at(0.0, 7.0));
    }
}

fn footer(canvas: &mut Canvas, title: &str) {
    canvas.centred(title, pen(1.0, DIM).at(0.0, 170.0));
    canvas.text(text("stall"), pen(1.0, DIM).at(6.0, 170.0));
}

fn gauges(canvas: &mut Canvas, status: &Status<'_>, feel: Feel) {
    fury(canvas, status.record, feel);
    if status.mortal {
        health(canvas, status.record);
    }
}

fn fury(canvas: &mut Canvas, record: &Record, feel: Feel) {
    let full = record.fury >= FURY;
    let blink = (feel.clock / 150).is_multiple_of(2);
    let glow = if full && blink { INK } else { BAD };
    let word = if full { text("unleash") } else { text("fury") };
    canvas.text(word, pen(1.0, glow).at(224.0, 29.0));
    bar(canvas, Bar { y: 29.0, fill: part(record.fury, FURY), colour: glow });
}

fn health(canvas: &mut Canvas, record: &Record) {
    let lives = u16::try_from(record.lives.min(6)).unwrap_or(0);
    for at in 0..lives {
        let x = f32::from(at).mul_add(-10.0, 306.0);
        canvas.art(&HEART, stamp(x, 6.0, 1.0));
    }
    canvas.text(text("focus"), pen(1.0, DIM).at(224.0, 19.0));
    bar(canvas, Bar { y: 19.0, fill: part(record.focus, FOCUS), colour: GOLD });
}

fn bar(canvas: &mut Canvas, bar: Bar) {
    canvas.rect(area(258.0, bar.y, (56.0, 6.0)), CAP);
    canvas.rect(area(258.0, bar.y, (56.0 * bar.fill, 6.0)), bar.colour);
}

pub(super) fn hint(canvas: &mut Canvas, fight: &Fight) {
    let Some(key) = fight.nearest().and_then(Foe::wants).filter(|_| fight.hinted()) else { return };
    let finger = finger_of(key);
    let name = text(&format!("finger{finger}"));
    canvas.centred(name, pen(1.0, colour_of(finger)).at(0.0, 40.0));
    hands(canvas, &[finger], stamp(123.0, TALL - 39.0, 0.35));
}
