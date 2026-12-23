use super::Feel;
use super::board::{colour_of, hands};
use crate::art::stamp;
use crate::canvas::{Canvas, TALL, area, part};
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, INK};
use crate::text::pen;
use game_core::{FOCUS, FURY, Fight, Foe, Mode, finger_of, text};

#[derive(Debug, Clone, Copy)]
struct Bar {
    y: f32,
    fill: f32,
    colour: Colour,
}

pub(super) fn hud(canvas: &mut Canvas, fight: &Fight, feel: Feel) {
    let score = format!("{} {}", text("score"), fight.record.score);
    canvas.text(&score, pen(1.5, INK).at(6.0, 6.0));
    let best = format!("{} {}", text("hi"), feel.best.max(fight.record.score));
    canvas.text(&best, pen(1.0, DIM).at(6.0, 20.0));
    combo(canvas, fight);
    footer(canvas, fight);
    gauges(canvas, fight, feel);
    hint(canvas, fight);
}

fn combo(canvas: &mut Canvas, fight: &Fight) {
    let combo = format!("{} {}  X{}", text("combo"), fight.record.tally.combo, fight.multiplier());
    if fight.record.tally.combo > 1 {
        canvas.centred(&combo, pen(1.0, GOLD).at(0.0, 7.0));
    }
}

fn footer(canvas: &mut Canvas, fight: &Fight) {
    let place = format!("{} {}-{}", text("level"), fight.keys_lesson() + 1, fight.wave + 1);
    let title = if fight.mode == Mode::Spar { text("practice").to_owned() } else { place };
    canvas.centred(&title, pen(1.0, DIM).at(0.0, 169.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn gauges(canvas: &mut Canvas, fight: &Fight, feel: Feel) {
    fury(canvas, fight, feel);
    if fight.mode == Mode::Real {
        health(canvas, fight);
    }
}

fn fury(canvas: &mut Canvas, fight: &Fight, feel: Feel) {
    let full = fight.record.fury >= FURY;
    let blink = (feel.clock / 150).is_multiple_of(2);
    let glow = if full && blink { INK } else { BAD };
    let word = if full { text("unleash") } else { text("fury") };
    canvas.text(word, pen(1.0, glow).at(224.0, 29.0));
    bar(canvas, Bar { y: 29.0, fill: part(fight.record.fury, FURY), colour: glow });
}

fn health(canvas: &mut Canvas, fight: &Fight) {
    let lives = u16::try_from(fight.record.lives.min(6)).unwrap_or(0);
    for at in 0..lives {
        let x = f32::from(at).mul_add(-11.0, 306.0);
        canvas.rect(area(x, 6.0, (8.0, 8.0)), BAD);
    }
    canvas.text(text("focus"), pen(1.0, DIM).at(224.0, 19.0));
    bar(canvas, Bar { y: 19.0, fill: part(fight.record.focus, FOCUS), colour: GOLD });
}

fn bar(canvas: &mut Canvas, bar: Bar) {
    canvas.rect(area(258.0, bar.y, (56.0, 6.0)), CAP);
    canvas.rect(area(258.0, bar.y, (56.0 * bar.fill, 6.0)), bar.colour);
}

fn hint(canvas: &mut Canvas, fight: &Fight) {
    let Some(key) = fight.nearest().and_then(Foe::wants).filter(|_| fight.hinted()) else { return };
    let finger = finger_of(key);
    let name = text(&format!("finger{finger}"));
    canvas.centred(name, pen(1.0, colour_of(finger)).at(0.0, 40.0));
    hands(canvas, &[finger], stamp(123.0, TALL - 39.0, 0.35));
}
