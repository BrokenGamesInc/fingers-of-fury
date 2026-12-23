use super::Shown;
use super::play::lane;
use crate::art::{NINJA, stamp};
use crate::canvas::{Canvas, area};
use crate::palette::{CAP, DIM, GOLD, INK, LEFT, RIGHT};
use crate::text::pen;
use game_core::{Score, Side, text};

pub(super) fn title(canvas: &mut Canvas, shown: Shown) {
    canvas.centred(text("title"), pen(3.0, GOLD).at(0.0, 22.0));
    canvas.art(&NINJA, stamp(136.0, 56.0, 4.0));
    if shown.feel.clock % 1000 < 700 {
        canvas.centred(text("start"), pen(1.5, INK).at(0.0, 122.0));
    }
    best(canvas, shown.progress.best);
    canvas.text(text("sound"), pen(1.0, DIM).at(6.0, 169.0));
}

fn best(canvas: &mut Canvas, percent: u32) {
    if percent > 0 {
        let line = format!("{} {percent}", text("best"));
        canvas.centred(&line, pen(1.0, DIM).at(0.0, 142.0));
    }
}

pub(super) fn result(canvas: &mut Canvas, score: Score) {
    let headline = if score.passed() { text("passed") } else { text("again") };
    canvas.centred(headline, pen(2.0, GOLD).at(0.0, 30.0));
    canvas.art(&NINJA, stamp(136.0, 60.0, 4.0));
    let caught = format!("{} {}/{}", text("caught"), score.catches, score.catches + score.mistakes);
    canvas.centred(&caught, pen(1.5, INK).at(0.0, 118.0));
    canvas.centred(text("next"), pen(1.5, INK).at(0.0, 144.0));
}

pub(super) fn lane_key(canvas: &mut Canvas, side: Side, lit: bool) {
    let (name, colour) = match side {
        Side::Left => (text("left"), LEFT),
        Side::Right => (text("right"), RIGHT),
    };
    let x = lane(side) - 13.0;
    canvas.rect(area(x, 138.0, (26.0, 26.0)), if lit { colour } else { CAP });
    canvas.text(name, pen(2.0, INK).at(x + 8.0, 141.0));
    canvas.rect(area(x + 8.0, 159.0, (10.0, 2.0)), INK);
}
