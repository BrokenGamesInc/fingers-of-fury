use super::board::{Keys, colour_of, hands, keyboard, named};
use crate::art::stamp;
use crate::canvas::{Canvas, area};
use crate::palette::{CAP, DIM, GOLD, INK};
use crate::text::pen;
use game_core::{Intro, Quiz, finger_of, keys_of, row_of, text};

pub(super) fn intro(canvas: &mut Canvas, intro: &Intro) {
    match intro.key() {
        Some(key) => meet(canvas, intro, key),
        None => rest(canvas, intro),
    }
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn rest(canvas: &mut Canvas, intro: &Intro) {
    canvas.centred(text("hold"), pen(1.0, GOLD).at(0.0, 10.0));
    canvas.centred(text("bump"), pen(1.0, INK).at(0.0, 24.0));
    let [left, right] = intro.held();
    let lit = if left { b'J' } else { b'F' };
    keyboard(canvas, Keys { known: &held(left, right), lit: Some(lit), top: 40.0, blank: false });
    hands(canvas, &[3, 4], stamp(91.0, 98.0, 0.9));
}

fn held(left: bool, right: bool) -> Vec<u8> {
    [(left, b'F'), (right, b'J')].iter().filter(|(down, _)| *down).map(|(_, key)| *key).collect()
}

fn advice(key: u8) -> &'static str {
    match key {
        b' ' => text("thumb"),
        b'F' => text("homeF"),
        b'J' => text("homeJ"),
        b'G' | b'H' => text("reach"),
        _ => text(["up", "home", "down"].get(row_of(key)).copied().unwrap_or("home")),
    }
}

fn meet(canvas: &mut Canvas, intro: &Intro, key: u8) {
    let finger = finger_of(key);
    words(canvas, key);
    let known = keys_of(intro.lesson);
    keyboard(canvas, Keys { known: &known, lit: Some(key), top: 40.0, blank: false });
    hands(canvas, &[finger], stamp(91.0, 98.0, 0.9));
    pips(canvas, intro.presses);
}

fn words(canvas: &mut Canvas, key: u8) {
    let finger = finger_of(key);
    canvas.centred(&named(key), pen(1.5, colour_of(finger)).at(0.0, 8.0));
    canvas.centred(advice(key), pen(1.0, INK).at(0.0, 24.0));
    canvas.text(text("press"), pen(1.0, DIM).at(214.0, 169.0));
}

fn pips(canvas: &mut Canvas, filled: u32) {
    for (at, x) in (0_u32..).zip([292.0, 302.0, 312.0]) {
        canvas.rect(area(x, 158.0, (6.0, 6.0)), if at < filled { GOLD } else { CAP });
    }
}

pub(super) fn quiz(canvas: &mut Canvas, quiz: &Quiz) {
    let name = text(if quiz.review { "warmup" } else { "quiz" });
    canvas.centred(name, pen(1.0, GOLD).at(0.0, 8.0));
    canvas.centred(&char::from(quiz.wanted).to_string(), pen(4.0, INK).at(0.0, 20.0));
    progress(canvas, quiz);
    help(canvas, (quiz.slips > 0).then_some(quiz.wanted), true);
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

#[doc = "The keyboard and the hands, with a key and its finger lit when one is to be shown. Without one a blank keyboard gives no key away."]
pub(super) fn help(canvas: &mut Canvas, lit: Option<u8>, blank: bool) {
    keyboard(canvas, Keys { known: &[], lit, top: 62.0, blank: blank && lit.is_none() });
    if let Some(key) = lit {
        hands(canvas, &[finger_of(key)], stamp(115.0, 119.0, 0.6));
    }
}

fn progress(canvas: &mut Canvas, quiz: &Quiz) {
    let line = format!("{}/{}", quiz.asked + 1, Quiz::prompts());
    canvas.text(&line, pen(1.0, DIM).at(284.0, 169.0));
}
